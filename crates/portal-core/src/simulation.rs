//! The simulation owns its time and resources. All command/event ordering is explicit.
use crate::{
    Config, Result,
    domain::*,
    math::smoothstep,
    physics::ballistics::{Ballistics, Body, Wall},
    units::{EnergyJ, VolumeM3},
};

/// A portal left open by an earlier shot. It keeps its own cycle (opening, stable,
/// collapsing) while the main state machine serves the next shot.
#[derive(Debug, Clone, Copy)]
struct Detached {
    id: u64,
    destination: usize,
    impact: Impact,
    stage: State,
    entered: f64,
    collapse_aperture: f64,
    close_reason: Reason,
    field_j: f64,
    opened_s: f64,
}

pub struct Simulation {
    config: Config,
    model: Ballistics,
    wall: Wall,
    tick: u64,
    sequence: u64,
    state: State,
    state_entered: f64,
    energy: EnergyJ,
    fluid: VolumeM3,
    destination: usize,
    projectile: Option<Body>,
    flight_s: f64,
    last_impact: Option<Impact>,
    shots_fired: u64,
    close_reason: Reason,
    last_fire_assessment: Option<crate::firing::Assessment>,
    collapse_aperture: f64,
    field_ledger: crate::network::FieldLedger,
    pose: crate::handheld::DevicePose,
    propellant_kg: f64,
    shot_plan: std::result::Result<crate::propulsion::ShotPlan, String>,
    fire_solution: Option<crate::handheld::FireSolution>,
    scan: Option<crate::handheld::SurfaceScan>,
    /// Portals of earlier shots still open, oldest first.
    detached: Vec<Detached>,
    /// Field energy deposited by the newest shot, released when its portal ends.
    current_field_j: f64,
    /// When the newest shot's mark landed.
    opened_s: f64,
}
fn aperture_at(c: &Config, stage: State, elapsed: f64, collapse_aperture: f64) -> f64 {
    match stage {
        State::Opening => smoothstep(elapsed / c.portal.opening_s),
        State::Stable => 1.0,
        State::Collapsing => collapse_aperture * (1.0 - smoothstep(elapsed / c.portal.collapse_s)),
        _ => 0.0,
    }
}
impl Simulation {
    pub fn new(config: Config) -> Result<Self> {
        config.validate()?;
        let pose = crate::handheld::DevicePose {
            emitter_m: config.world.emitter_m,
            // Kept unnormalized, like `world.aim`, so a static profile is bit-identical.
            sight: config.world.aim,
        };
        let propellant_kg = if config.propulsion.kind == crate::propulsion::PropulsionKind::Co2 {
            config.propulsion.cartridge_g * 1e-3
        } else {
            0.0
        };
        let mut sim = Self {
            pose,
            propellant_kg,
            shot_plan: Err(String::new()),
            fire_solution: None,
            scan: None,
            model: Ballistics::from_config(&config),
            wall: Wall::from_config(&config),
            energy: EnergyJ::new(config.device.initial_energy_j)?,
            fluid: VolumeM3::from_ml(config.fluid.capsule_ml)?,
            config,
            tick: 0,
            sequence: 0,
            state: State::Idle,
            state_entered: 0.0,
            destination: 0,
            projectile: None,
            flight_s: 0.0,
            last_impact: None,
            shots_fired: 0,
            close_reason: Reason::DurationElapsed,
            last_fire_assessment: None,
            collapse_aperture: 1.0,
            field_ledger: crate::network::FieldLedger::default(),
            detached: Vec::new(),
            current_field_j: 0.0,
            opened_s: 0.0,
        };
        sim.refresh_device(0.0);
        Ok(sim)
    }
    /// Effective configuration: `world.emitter_m`/`world.aim` follow the device pose
    /// and, for CO2/spring propulsion, `fluid.muzzle_speed_m_s` follows the propellant.
    pub fn config(&self) -> &Config {
        &self.config
    }
    /// Recompute propulsion, fire-control solution and scan after a pose or propellant change.
    /// Fixed propulsion without handheld mode leaves the configured emitter, aim and speed intact.
    fn refresh_device(&mut self, time: f64) {
        use crate::propulsion::PropulsionKind;
        self.shot_plan =
            crate::propulsion::plan_shot(&self.config, self.propellant_kg).map_err(|e| e.0);
        if let Ok(plan) = &self.shot_plan
            && self.config.propulsion.kind != PropulsionKind::Fixed
        {
            self.config.fluid.muzzle_speed_m_s = plan.muzzle_speed_m_s;
        }
        self.config.world.emitter_m = self.pose.emitter_m;
        let h = &self.config.handheld;
        self.fire_solution = (h.enabled && h.auto_correction)
            .then(|| crate::handheld::solve(&self.config, self.pose, self.destination, time))
            .flatten();
        self.config.world.aim = self
            .fire_solution
            .as_ref()
            .map_or(self.pose.sight, |f| f.launch_direction);
        self.scan = h
            .enabled
            .then(|| crate::handheld::scan(&self.config, self.pose, self.destination));
    }
    fn emit(&mut self, time: f64, kind: EventKind, events: &mut Vec<DomainEvent>) {
        self.sequence += 1;
        events.push(DomainEvent {
            tick: self.tick,
            sequence: self.sequence,
            time_s: time,
            kind,
        });
    }
    fn transition(&mut self, to: State, time: f64, events: &mut Vec<DomainEvent>) {
        let from = self.state;
        self.state = to;
        self.state_entered = time;
        self.emit(time, EventKind::StateChanged { from, to }, events);
    }
    fn set_energy(&mut self, value: f64) {
        self.energy = EnergyJ::new(value.clamp(0.0, self.config.device.capacity_j))
            .expect("finite validated energy balance");
    }
    fn miss(&mut self, reason: Reason, time: f64, events: &mut Vec<DomainEvent>) {
        let field = std::mem::take(&mut self.current_field_j);
        self.release_field(field, time, events);
        self.projectile = None;
        self.emit(time, EventKind::ShotMissed { reason }, events);
        self.transition(State::Idle, time, events);
    }
    /// Field energy of one portal (or failed shot) returned as heat.
    fn release_field(&mut self, amount_j: f64, time: f64, events: &mut Vec<DomainEvent>) {
        let heat_j = amount_j.min(self.field_ledger.stored_j);
        if heat_j > 0.0 {
            self.field_ledger.stored_j -= heat_j;
            self.field_ledger.released_to_heat_j += heat_j;
            self.emit(time, EventKind::FieldReleased { heat_j }, events);
        }
    }
    fn network_plan(&self) -> Option<crate::network::EnergyPlan> {
        self.config
            .network
            .enabled
            .then(|| crate::network::plan(&self.config, self.destination, self.energy.get()))
    }
    fn energy_target(&self) -> f64 {
        self.network_plan()
            .map_or(self.config.device.fire_threshold_j, |p| p.required_charge_j)
    }
    fn holding_power(&self) -> f64 {
        self.holding_power_to(self.destination)
    }
    fn holding_power_to(&self, destination: usize) -> f64 {
        self.config
            .network
            .enabled
            .then(|| crate::network::plan(&self.config, destination, self.energy.get()))
            .map_or(self.config.device.drain_power_w, |p| p.maintenance_w)
    }
    /// Put the newest shot's open portal aside so the main state can serve a new shot.
    fn detach_current(&mut self) {
        if let (State::Opening | State::Stable | State::Collapsing, Some(impact)) =
            (self.state, self.last_impact)
        {
            self.detached.push(Detached {
                id: self.shots_fired,
                destination: self.destination,
                impact,
                stage: self.state,
                entered: self.state_entered,
                collapse_aperture: self.collapse_aperture,
                close_reason: self.close_reason,
                field_j: std::mem::take(&mut self.current_field_j),
                opened_s: self.opened_s,
            });
        }
    }
    fn close_detached(
        &mut self,
        index: usize,
        reason: Reason,
        time: f64,
        events: &mut Vec<DomainEvent>,
    ) {
        let d = &mut self.detached[index];
        d.collapse_aperture =
            aperture_at(&self.config, d.stage, time - d.entered, d.collapse_aperture);
        d.stage = State::Collapsing;
        d.entered = time;
        d.close_reason = reason;
        let id = d.id;
        self.emit(time, EventKind::PortalClosing { id, reason }, events);
    }
    /// With the newest portal opening, collapse the oldest ones beyond `portal.max_open`.
    fn enforce_limit(&mut self, time: f64, events: &mut Vec<DomainEvent>) {
        loop {
            let open: Vec<usize> = (0..self.detached.len())
                .filter(|&i| self.detached[i].stage != State::Collapsing)
                .collect();
            if open.len() < self.config.portal.max_open {
                return;
            }
            self.close_detached(open[0], Reason::PortalLimit, time, events);
        }
    }
    /// Advance the earlier portals over `[start, end]`. Project rule: when the energy left
    /// cannot hold every stable portal over this tick, the oldest ones close first (at the
    /// start of the tick) until the rest is covered.
    fn advance_detached(&mut self, start: f64, end: f64, events: &mut Vec<DomainEvent>) {
        loop {
            let need: f64 = self
                .detached
                .iter()
                .filter(|d| d.stage == State::Stable)
                .map(|d| {
                    let left = (self.config.portal.stability_s - (start - d.entered)).max(0.0);
                    self.holding_power_to(d.destination) * left.min(end - start)
                })
                .sum();
            if need <= self.energy.get() + 1e-9 {
                break;
            }
            let oldest = self
                .detached
                .iter()
                .position(|d| d.stage == State::Stable)
                .expect("a stable portal needs energy");
            self.close_detached(oldest, Reason::EnergyDepleted, start, events);
        }
        let mut index = self.detached.len();
        while index > 0 {
            index -= 1;
            let mut time = start;
            while time < end - 1e-12 {
                let d = self.detached[index];
                let remaining = end - time;
                match d.stage {
                    State::Opening => {
                        let at = d.entered + self.config.portal.opening_s;
                        if at > end + 1e-12 {
                            break;
                        }
                        time = at.max(time);
                        let d = &mut self.detached[index];
                        d.stage = State::Stable;
                        d.entered = time;
                        let (id, destination) = (d.id, d.destination);
                        self.emit(time, EventKind::PortalOpened { id, destination }, events);
                    }
                    State::Stable => {
                        let duration =
                            (self.config.portal.stability_s - (time - d.entered)).max(0.0);
                        let power = self.holding_power_to(d.destination);
                        let dt = remaining.min(duration);
                        self.set_energy(self.energy.get() - power * dt);
                        time += dt;
                        if duration <= remaining + 1e-12 {
                            self.close_detached(index, Reason::DurationElapsed, time, events);
                        } else {
                            break;
                        }
                    }
                    _ => {
                        let at = d.entered + self.config.portal.collapse_s;
                        if at > end + 1e-12 {
                            break;
                        }
                        time = at.max(time);
                        self.release_field(d.field_j, time, events);
                        self.emit(
                            time,
                            EventKind::PortalClosed {
                                id: d.id,
                                reason: d.close_reason,
                            },
                            events,
                        );
                        self.detached.remove(index);
                        break;
                    }
                }
            }
        }
    }
    fn close(&mut self, reason: Reason, time: f64, events: &mut Vec<DomainEvent>) {
        self.collapse_aperture = if self.state == State::Opening {
            smoothstep((time - self.state_entered) / self.config.portal.opening_s)
        } else {
            1.0
        };
        self.close_reason = reason;
        let id = self.shots_fired;
        self.emit(time, EventKind::PortalClosing { id, reason }, events);
        self.transition(State::Collapsing, time, events);
    }
    fn command(&mut self, command: Command, time: f64, events: &mut Vec<DomainEvent>) {
        match command {
            Command::Fire => {
                // One shot at a time; an open portal does not block the next shot.
                if matches!(
                    self.state,
                    State::Charging | State::Firing | State::InFlight
                ) {
                    self.emit(
                        time,
                        EventKind::CommandRejected {
                            reason: Reason::Busy,
                        },
                        events,
                    );
                } else if self.fluid.ml() + 1e-8 < self.config.fluid.shot_ml {
                    self.emit(
                        time,
                        EventKind::CommandRejected {
                            reason: Reason::InsufficientFluid,
                        },
                        events,
                    );
                } else if self.shot_plan.is_err() {
                    self.emit(
                        time,
                        EventKind::CommandRejected {
                            reason: Reason::PropellantDepleted,
                        },
                        events,
                    );
                } else {
                    if !self.check_fire(time, events) {
                        return;
                    }
                    self.detach_current();
                    self.last_impact = None;
                    self.flight_s = 0.0;
                    let to = if self.energy.get() + 1e-8 >= self.energy_target() {
                        State::Firing
                    } else {
                        State::Charging
                    };
                    self.transition(to, time, events);
                }
            }
            Command::SelectDestination { index } => {
                if self.state != State::Idle {
                    self.emit(
                        time,
                        EventKind::CommandRejected {
                            reason: Reason::Busy,
                        },
                        events,
                    );
                } else if index >= self.config.portal.destinations.len() {
                    self.emit(
                        time,
                        EventKind::CommandRejected {
                            reason: Reason::InvalidDestination,
                        },
                        events,
                    );
                } else {
                    self.destination = index;
                    self.emit(time, EventKind::DestinationSelected { index }, events);
                    // Exit levelling and navigation depend on the selected exit.
                    if self.config.handheld.enabled {
                        self.refresh_device(time);
                    }
                }
            }
            Command::Aim { emitter_m, sight } => {
                let pose = crate::handheld::DevicePose { emitter_m, sight };
                if crate::handheld::validate_pose(&self.config, pose).is_err() {
                    self.emit(
                        time,
                        EventKind::CommandRejected {
                            reason: Reason::InvalidAim,
                        },
                        events,
                    );
                } else if pose != self.pose {
                    self.pose = pose;
                    self.refresh_device(time);
                }
            }
            Command::Cancel => {
                match self.state {
                    State::Idle | State::Collapsing => {}
                    State::Charging => self.transition(State::Idle, time, events),
                    State::Firing | State::InFlight => self.miss(Reason::Cancelled, time, events),
                    State::Opening | State::Stable => self.close(Reason::Cancelled, time, events),
                }
                for i in 0..self.detached.len() {
                    if self.detached[i].stage != State::Collapsing {
                        self.close_detached(i, Reason::Cancelled, time, events);
                    }
                }
            }
        }
    }
    fn check_fire(&mut self, time: f64, events: &mut Vec<DomainEvent>) -> bool {
        if let Some(plan) = self.network_plan()
            && let Some(&reason) = plan.reasons.first()
        {
            self.emit(time, EventKind::CommandRejected { reason }, events);
            return false;
        }
        if !self.config.firing.enabled {
            return true;
        }
        let assessment = crate::firing::assess(&self.config, time)
            .expect("validated configuration and simulation time");
        let reason = assessment.reasons.first().copied();
        self.last_fire_assessment = Some(assessment);
        if let Some(reason) = reason {
            self.emit(time, EventKind::CommandRejected { reason }, events);
            false
        } else {
            true
        }
    }
    /// One fixed physics tick. Events use tick=1 for the interval `[0,h]`.
    /// Transitions are located inside the tick; FIRING is instantaneous but observable as events.
    pub fn step(&mut self, commands: &[Command]) -> Vec<DomainEvent> {
        let h = self.config.simulation.step_s;
        let mut time = self.tick as f64 * h;
        let start = time;
        self.tick += 1;
        let end = self.tick as f64 * h;
        let mut events = Vec::new();
        let first_sequence = self.sequence;
        for &command in commands {
            self.command(command, time, &mut events);
        }
        // Acyclic transitions consume time, except the finite chain of instantaneous events.
        // No catch-up simulation and no dropped ticks occur here.
        while time < end - 1e-12 {
            let remaining = end - time;
            match self.state {
                State::Idle => break,
                State::Charging => {
                    let d = &self.config.device;
                    let power = d.reactor_power_w * d.efficiency - d.auxiliary_power_w;
                    let target = self.energy_target();
                    let needed = ((target - self.energy.get()) / power).max(0.0);
                    let dt = remaining.min(needed);
                    self.set_energy(self.energy.get() + power * dt);
                    time += dt;
                    if needed <= remaining + 1e-12 {
                        self.set_energy(target);
                        self.transition(State::Firing, time, &mut events);
                    }
                }
                State::Firing => {
                    // Charging may span a gust phase: evaluate again before consuming the dose.
                    if !self.check_fire(time, &mut events) {
                        self.transition(State::Idle, time, &mut events);
                        continue;
                    }
                    let Ok(shot) = self.shot_plan else {
                        self.emit(
                            time,
                            EventKind::CommandRejected {
                                reason: Reason::PropellantDepleted,
                            },
                            &mut events,
                        );
                        self.transition(State::Idle, time, &mut events);
                        continue;
                    };
                    let dose = self.config.fluid.shot_ml;
                    self.fluid =
                        VolumeM3::from_ml((self.fluid.ml() - dose).max(0.0)).expect("valid dose");
                    if let Some(plan) = self.network_plan() {
                        self.set_energy(self.energy.get() - plan.shot_debit_j);
                        self.field_ledger.deposited_j += plan.deposited_field_j;
                        self.field_ledger.stored_j += plan.deposited_field_j;
                        self.current_field_j = plan.deposited_field_j;
                        self.field_ledger.conversion_loss_j += plan.conversion_loss_j;
                        self.emit(
                            time,
                            EventKind::FieldEnergized {
                                deposited_j: plan.deposited_field_j,
                                conversion_loss_j: plan.conversion_loss_j,
                                positive_phase_j: plan.positive_phase_j,
                                opposite_phase_j: plan.opposite_phase_j,
                            },
                            &mut events,
                        );
                    } else {
                        self.set_energy(self.energy.get() - self.config.device.firing_cost_j);
                    }
                    self.projectile = Some(Body {
                        position: self.config.world.emitter_m,
                        velocity: self.config.world.aim.normalized().unwrap()
                            * self.config.fluid.muzzle_speed_m_s,
                    });
                    self.flight_s = 0.0;
                    self.shots_fired += 1;
                    self.emit(
                        time,
                        EventKind::ShotFired {
                            mass_kg: self.model.mass_kg,
                            volume_ml: dose,
                        },
                        &mut events,
                    );
                    if self.config.propulsion.kind != crate::propulsion::PropulsionKind::Fixed {
                        self.propellant_kg = (self.propellant_kg - shot.gas_used_kg).max(0.0);
                        self.emit(
                            time,
                            EventKind::PropellantUsed {
                                muzzle_speed_m_s: shot.muzzle_speed_m_s,
                                kinetic_j: shot.kinetic_j,
                                input_work_j: shot.input_work_j,
                                gas_used_kg: shot.gas_used_kg,
                                gas_remaining_kg: self.propellant_kg,
                                recoil_impulse_n_s: shot.recoil_impulse_n_s,
                            },
                            &mut events,
                        );
                        self.refresh_device(time);
                    }
                    if self.fluid.ml() + 1e-8 < dose * 2.0 {
                        self.emit(
                            time,
                            EventKind::FluidLow {
                                remaining_ml: self.fluid.ml(),
                            },
                            &mut events,
                        );
                    }
                    self.transition(State::InFlight, time, &mut events);
                }
                State::InFlight => {
                    let body = self.projectile.expect("in-flight body");
                    let duration = remaining
                        .min((self.config.simulation.max_flight_s - self.flight_s).max(0.0));
                    if !self.model.step_is_resolved(body, duration) {
                        self.miss(Reason::NumericalInstability, time, &mut events);
                        continue;
                    }
                    let hit = crate::scene::first_contact(
                        &self.config,
                        &self.model,
                        body,
                        time,
                        duration,
                    );
                    if let Some(hit) = hit {
                        let dt = hit.dt_s;
                        let impact = hit.body;
                        time += dt;
                        self.flight_s += dt;
                        self.projectile = None;
                        if !impact.position.is_finite() || !impact.velocity.is_finite() {
                            self.miss(Reason::NumericalInstability, time, &mut events);
                        } else if hit.surface == crate::scene::Surface::OutsideWall {
                            self.miss(Reason::OutsideWall, time, &mut events);
                        } else if !crate::opening::accepts(&self.config, hit.surface) {
                            if let crate::scene::Surface::Obstacle { index } = hit.surface {
                                self.emit(
                                    time,
                                    EventKind::ObstacleImpact {
                                        obstacle: self.config.world.obstacles[index].id.clone(),
                                        position: impact.position,
                                        flight_s: self.flight_s,
                                    },
                                    &mut events,
                                );
                                self.miss(Reason::ObstacleImpact, time, &mut events);
                            } else {
                                self.miss(Reason::GroundImpact, time, &mut events);
                            }
                        } else {
                            // A molded mark follows the jet as it arrives, not the barrel.
                            let heading = if self.config.portal.drape {
                                impact.velocity
                            } else {
                                self.config.world.aim
                            };
                            let opening = crate::opening::opening(
                                &self.config,
                                hit.surface,
                                impact.position,
                                heading,
                            );
                            let drape =
                                opening.filter(|_| self.config.portal.drape).and_then(|o| {
                                    crate::drape::Drape::new(
                                        &self.config,
                                        impact.position,
                                        o.normal,
                                        heading,
                                    )
                                });
                            let (normal, up) = crate::opening::frame(
                                &self.config,
                                hit.surface,
                                impact.position,
                                self.config.world.aim,
                            )
                            .unwrap_or((self.wall.normal, self.wall.up));
                            self.last_impact = Some(Impact {
                                position: impact.position,
                                flight_s: self.flight_s,
                                opening_center_m: opening.map_or(impact.position, |o| o.center_m),
                                surface: hit.surface,
                                opening_normal: opening.map_or(normal, |o| o.normal),
                                opening_up: opening.map_or(up, |o| o.up),
                                drape,
                            });
                            self.emit(
                                time,
                                EventKind::Impact {
                                    position: impact.position,
                                    flight_s: self.flight_s,
                                    surface: hit.surface,
                                    opening_center: opening.map(|o| o.center_m),
                                    opening_normal: opening.map(|o| o.normal),
                                    opening_up: opening.map(|o| o.up),
                                },
                                &mut events,
                            );
                            if let Some(opening) = opening {
                                self.set_energy(
                                    self.energy.get() - self.config.device.opening_cost_j,
                                );
                                self.enforce_limit(time, &mut events);
                                self.opened_s = time;
                                self.transition(State::Opening, time, &mut events);
                                if self.config.network.enabled {
                                    self.emit(
                                        time,
                                        EventKind::PortalPairLinked {
                                            id: self.shots_fired,
                                            destination: self.destination,
                                            entry: opening.mouth(),
                                            exit: crate::network::exit(
                                                &self.config,
                                                self.destination,
                                            ),
                                        },
                                        &mut events,
                                    );
                                }
                            } else {
                                self.miss(Reason::SurfaceTooSmall, time, &mut events);
                            }
                        }
                    } else {
                        let next = self.model.advance_at(body, duration, time);
                        self.flight_s += duration;
                        time += duration;
                        if !next.position.is_finite() || !next.velocity.is_finite() {
                            self.miss(Reason::NumericalInstability, time, &mut events);
                        } else {
                            self.projectile = Some(next);
                        }
                        if self.state == State::InFlight
                            && self.flight_s >= self.config.simulation.max_flight_s - 1e-10
                        {
                            self.miss(Reason::FlightExpired, time, &mut events);
                        }
                    }
                }
                State::Opening => {
                    let needed =
                        (self.config.portal.opening_s - (time - self.state_entered)).max(0.0);
                    let dt = remaining.min(needed);
                    time += dt;
                    if needed <= remaining + 1e-12 {
                        self.transition(State::Stable, time, &mut events);
                        self.emit(
                            time,
                            EventKind::PortalOpened {
                                id: self.shots_fired,
                                destination: self.destination,
                            },
                            &mut events,
                        );
                    }
                }
                State::Stable => {
                    let duration =
                        (self.config.portal.stability_s - (time - self.state_entered)).max(0.0);
                    let power = self.holding_power();
                    let energy_time = if power > 0.0 {
                        self.energy.get() / power
                    } else {
                        f64::INFINITY
                    };
                    let dt = remaining.min(duration).min(energy_time);
                    self.set_energy(self.energy.get() - power * dt);
                    time += dt;
                    // Energy depletion wins an exact tie; both decisions use the first event time.
                    if energy_time <= remaining + 1e-12 && energy_time <= duration + 1e-12 {
                        self.close(Reason::EnergyDepleted, time, &mut events);
                    } else if duration <= remaining + 1e-12 {
                        self.close(Reason::DurationElapsed, time, &mut events);
                    }
                }
                State::Collapsing => {
                    let needed =
                        (self.config.portal.collapse_s - (time - self.state_entered)).max(0.0);
                    let dt = remaining.min(needed);
                    time += dt;
                    if needed <= remaining + 1e-12 {
                        let field = std::mem::take(&mut self.current_field_j);
                        self.release_field(field, time, &mut events);
                        self.emit(
                            time,
                            EventKind::PortalClosed {
                                id: self.shots_fired,
                                reason: self.close_reason,
                            },
                            &mut events,
                        );
                        self.transition(State::Idle, time, &mut events);
                    }
                }
            }
        }
        self.advance_detached(start, end, &mut events);
        // Earlier portals interleave with the main chain: order by time (stable) and
        // renumber, so sequence and time stay monotonic together.
        events.sort_by(|a, b| a.time_s.total_cmp(&b.time_s));
        for (i, e) in events.iter_mut().enumerate() {
            e.sequence = first_sequence + 1 + i as u64;
        }
        events
    }
    fn portal_views(&self, time_s: f64, aperture: f64) -> Vec<PortalView> {
        let pair = |id, destination, impact: Impact, aperture| {
            self.config
                .network
                .enabled
                .then(|| crate::network::PortalPair {
                    id,
                    destination,
                    entry: impact.mouth(),
                    exit: crate::network::exit(&self.config, destination),
                    aperture,
                })
        };
        let mut out: Vec<PortalView> = self
            .detached
            .iter()
            .map(|d| {
                let aperture = aperture_at(
                    &self.config,
                    d.stage,
                    time_s - d.entered,
                    d.collapse_aperture,
                );
                PortalView {
                    id: d.id,
                    destination: d.destination,
                    stage: d.stage,
                    stage_entered_s: d.entered,
                    opened_s: d.opened_s,
                    aperture,
                    impact: d.impact,
                    pair: pair(d.id, d.destination, d.impact, aperture),
                }
            })
            .collect();
        if matches!(
            self.state,
            State::Opening | State::Stable | State::Collapsing
        ) && let Some(impact) = self.last_impact
        {
            out.push(PortalView {
                id: self.shots_fired,
                destination: self.destination,
                stage: self.state,
                stage_entered_s: self.state_entered,
                opened_s: self.opened_s,
                aperture,
                impact,
                pair: pair(self.shots_fired, self.destination, impact, aperture),
            });
        }
        out
    }
    pub fn snapshot(&self) -> Snapshot {
        let time_s = self.tick as f64 * self.config.simulation.step_s;
        let elapsed = (time_s - self.state_entered).max(0.0);
        let aperture = aperture_at(&self.config, self.state, elapsed, self.collapse_aperture);
        let remaining_s = if self.state == State::Stable {
            let timer = (self.config.portal.stability_s - elapsed).max(0.0);
            if self.holding_power() > 0.0 {
                timer.min(self.energy.get() / self.holding_power())
            } else {
                timer
            }
        } else {
            0.0
        };
        Snapshot {
            portals: self.portal_views(time_s, aperture),
            field_ledger: self.field_ledger,
            energy_plan: self.network_plan(),
            portal_pair: if self.config.network.enabled
                && matches!(
                    self.state,
                    State::Opening | State::Stable | State::Collapsing
                ) {
                self.last_impact.map(|impact| crate::network::PortalPair {
                    id: self.shots_fired,
                    destination: self.destination,
                    entry: impact.mouth(),
                    exit: crate::network::exit(&self.config, self.destination),
                    aperture,
                })
            } else {
                None
            },
            environment: crate::environment::snapshot(&self.config, time_s),
            first_solid: crate::scene::range(&self.config, self.pose.emitter_m, self.pose.sight),
            last_fire_assessment: self.last_fire_assessment.clone(),
            tick: self.tick,
            time_s,
            state: self.state,
            state_entered_s: self.state_entered,
            energy_j: self.energy.get(),
            capacity_j: self.config.device.capacity_j,
            fluid_ml: self.fluid.ml(),
            charge_fraction: (self.energy.get() / self.energy_target()).clamp(0.0, 1.0),
            stability_percent: 100.0 * (self.energy.get() / self.energy_target()).clamp(0.0, 1.0),
            remaining_s,
            aperture,
            destination: self.destination,
            destination_name: self.config.portal.destinations[self.destination].clone(),
            projectile: self.projectile,
            flight_s: self.flight_s,
            last_impact: self.last_impact,
            shots_fired: self.shots_fired,
            device: self.pose,
            launch_direction: self.config.world.aim,
            muzzle_speed_m_s: self.config.fluid.muzzle_speed_m_s,
            propellant_kg: self.propellant_kg,
            shot_plan: self.shot_plan.as_ref().ok().copied(),
            fire_solution: self.fire_solution.clone(),
            scan: self.scan.clone(),
        }
    }
}
