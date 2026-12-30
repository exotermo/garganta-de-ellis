use portal_core::{
    Command, Config, EventKind, Simulation, State,
    clock::FixedClock,
    domain::Reason,
    math::Vec3,
    physics::{
        self,
        ballistics::{Ballistics, Body},
        optics::{RayStatus, TraceSettings, trace_ellis},
    },
};

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b}, tolerance {tol}");
}
fn fast_config() -> Config {
    let mut c = Config::default();
    c.device.initial_energy_j = c.device.fire_threshold_j;
    c.portal.opening_s = 0.01;
    c.portal.stability_s = 0.05;
    c.portal.collapse_s = 0.01;
    c
}
fn cycle(sim: &mut Simulation) -> Vec<portal_core::DomainEvent> {
    let mut events = sim.step(&[Command::Fire]);
    for _ in 0..20000 {
        if sim.snapshot().state == State::Idle {
            return events;
        }
        events.extend(sim.step(&[]));
    }
    panic!("cycle failed to terminate");
}

#[test]
fn default_file_roundtrips_and_rejects_unknown_or_inconsistent_parameters() {
    let c = Config::from_toml(include_str!("../../../config/default.toml")).unwrap();
    Config::from_toml(&c.to_toml().unwrap()).unwrap();
    assert!(Config::from_toml("schemma_version=1").is_err());
    assert!(Config::from_toml("[device]\nefficiency=nan").is_err());
    let mut bad = c.clone();
    bad.device.fire_threshold_j = bad.device.capacity_j * 2.0;
    assert!(bad.validate().is_err());
    bad = c.clone();
    bad.world.aim = Vec3::ZERO;
    assert!(bad.validate().is_err());
    bad = c.clone();
    bad.device.firing_cost_j = bad.device.fire_threshold_j;
    assert!(bad.validate().is_err());
}
#[test]
fn free_fall_and_horizontal_launch_match_analytic_solution() {
    let mut c = Config::default();
    c.fluid.drag_coefficient = 0.0;
    let model = Ballistics::from_config(&c);
    let mut b = Body {
        position: Vec3::new(1.0, 10.0, 0.0),
        velocity: Vec3::new(0.0, 0.0, 40.0),
    };
    for _ in 0..240 {
        b = model.advance(b, 1.0 / 240.0);
    }
    near(b.position.y, 10.0 - 4.903325, 1e-8);
    near(b.position.z, 40.0, 1e-8);
    near(b.velocity.y, -9.80665, 1e-8);
}
#[test]
fn drag_uses_wind_relative_velocity_and_dissipates_energy() {
    let c = Config::default();
    let model = Ballistics::from_config(&c);
    let b = Body {
        position: Vec3::ZERO,
        velocity: Vec3::new(10.0, 0.0, 40.0),
    };
    let drag = model.acceleration(b) - Vec3::new(0.0, -c.earth.gravity_m_s2, 0.0);
    assert!(drag.dot(b.velocity) < 0.0);
    let windy = Ballistics {
        wind: b.velocity,
        ..model
    };
    near(windy.acceleration(b).z, 0.0, 1e-12);
    near(
        model
            .acceleration(Body {
                velocity: Vec3::ZERO,
                ..b
            })
            .x,
        0.0,
        1e-12,
    );
}
#[test]
fn rk4_drag_converges_and_collision_is_refined() {
    let c = Config::default();
    let model = Ballistics::from_config(&c);
    let initial = Body {
        position: Vec3::new(0.0, 20.0, 0.0),
        velocity: Vec3::new(0.0, 4.0, 40.0),
    };
    let integrate = |n| {
        let mut b = initial;
        for _ in 0..n {
            b = model.advance(b, 1.0 / f64::from(n));
        }
        b
    };
    let a = integrate(10);
    let b = integrate(20);
    let d = integrate(40);
    let e1 = (a.position - b.position).length();
    let e2 = (b.position - d.position).length();
    assert!(e2 < 1e-3);
    assert!(e1 / e2 > 12.0 && e1 / e2 < 20.0, "ratio {}", e1 / e2);
    let (time, hit) = model
        .crossing(initial, 0.2, Vec3::new(0.0, 0.0, 4.0), Vec3::Z)
        .unwrap();
    assert!(time > 0.1 && time < 0.2);
    near(hit.position.z, 4.0, 1e-7);
}
#[test]
fn full_cycle_obeys_energy_volume_timing_and_event_order() {
    let c = Config::default();
    let mut sim = Simulation::new(c.clone()).unwrap();
    let events = cycle(&mut sim);
    let snapshot = sim.snapshot();
    assert_eq!(snapshot.state, State::Idle);
    assert_eq!(snapshot.shots_fired, 1);
    near(snapshot.fluid_ml, 105.0, 1e-8);
    near(snapshot.energy_j, 2.5e6, 1e-3);
    let fired = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::ShotFired { .. }))
        .unwrap();
    near(fired.time_s, 2.0, c.simulation.step_s);
    let opened = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::PortalOpened { .. }))
        .unwrap();
    let closing = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::PortalClosing { .. }))
        .unwrap();
    near(closing.time_s - opened.time_s, 60.0, c.simulation.step_s);
    assert!(
        events
            .windows(2)
            .all(|w| w[0].sequence < w[1].sequence && w[0].time_s <= w[1].time_s + 1e-10)
    );
    near(snapshot.last_impact.unwrap().position.z, 4.0, 1e-6);
}
#[test]
fn ninth_shot_is_refused_without_consuming_resources() {
    let mut sim = Simulation::new(fast_config()).unwrap();
    for _ in 0..8 {
        let events = cycle(&mut sim);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e.kind, EventKind::ShotFired { .. }))
                .count(),
            1
        );
    }
    let before = sim.snapshot();
    let events = sim.step(&[Command::Fire]);
    let after = sim.snapshot();
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::CommandRejected {
            reason: Reason::InsufficientFluid
        }
    )));
    near(after.fluid_ml, 0.0, 1e-8);
    near(before.energy_j, after.energy_j, 1e-8);
    assert_eq!(after.shots_fired, 8);
}
#[test]
fn cancellation_busy_commands_and_invalid_destinations_are_explicit() {
    let mut sim = Simulation::new(Config::default()).unwrap();
    let invalid = sim.step(&[Command::SelectDestination { index: 99 }]);
    assert!(matches!(
        invalid[0].kind,
        EventKind::CommandRejected {
            reason: Reason::InvalidDestination
        }
    ));
    sim.step(&[Command::Fire]);
    let events = sim.step(&[Command::Fire]);
    assert!(matches!(
        events[0].kind,
        EventKind::CommandRejected {
            reason: Reason::Busy
        }
    ));
    let energy = sim.snapshot().energy_j;
    sim.step(&[Command::Cancel]);
    assert_eq!(sim.snapshot().state, State::Idle);
    near(sim.snapshot().fluid_ml, 120.0, 1e-8);
    near(sim.snapshot().energy_j, energy, 1e-8);
}
#[test]
fn surface_too_small_and_energy_depletion_have_distinct_reasons() {
    let mut c = fast_config();
    c.world.wall_width_m = 0.5;
    let mut sim = Simulation::new(c).unwrap();
    assert!(cycle(&mut sim).iter().any(|e| matches!(
        e.kind,
        EventKind::ShotMissed {
            reason: Reason::SurfaceTooSmall
        }
    )));
    let mut c = fast_config();
    c.device.drain_power_w = 1e12;
    let mut sim = Simulation::new(c).unwrap();
    assert!(cycle(&mut sim).iter().any(|e| matches!(
        e.kind,
        EventKind::PortalClosing {
            reason: Reason::EnergyDepleted,
            ..
        }
    )));
    near(sim.snapshot().energy_j, 0.0, 1e-8);
}
#[test]
fn clock_preserves_backlog_without_enlarging_ticks() {
    let mut clock = FixedClock::new(0.01, 5).unwrap();
    let batch = clock.accumulate(0.2).unwrap();
    assert_eq!(batch.ticks, 5);
    near(batch.backlog_s, 0.15, 1e-12);
    let mut count = batch.ticks;
    for _ in 0..5 {
        count += clock.accumulate(0.0).unwrap().ticks;
    }
    assert_eq!(count, 20);
    assert!(clock.accumulate(f64::NAN).is_err());
}
#[test]
fn replay_matches_and_destination_is_recorded() {
    let mut a = Simulation::new(fast_config()).unwrap();
    let mut b = Simulation::new(fast_config()).unwrap();
    for tick in 0..200 {
        let commands = if tick == 0 {
            vec![Command::SelectDestination { index: 1 }, Command::Fire]
        } else {
            vec![]
        };
        let ea = a.step(&commands);
        let eb = b.step(&commands);
        assert_eq!(format!("{ea:?}"), format!("{eb:?}"));
        near(a.snapshot().energy_j, b.snapshot().energy_j, 1e-10);
    }
    assert_eq!(a.snapshot().destination_name, "BETA");
}
#[test]
fn ellis_radial_transmitted_reflected_and_null_constraint() {
    let settings = TraceSettings {
        step: 0.01,
        cutoff: 40.0,
        max_steps: 20000,
    };
    let ray = |j: f64| trace_ellis(3.0, j, -(1.0 - j * j / 10.0).sqrt(), settings);
    let radial = ray(0.0);
    assert_eq!(radial.status, RayStatus::Destination);
    near(radial.angle, 0.0, 1e-10);
    let transmitted = ray(0.5);
    assert_eq!(transmitted.status, RayStatus::Destination);
    assert!(transmitted.max_constraint_error < 1e-8);
    assert_eq!(ray(1.5).status, RayStatus::Source);
    assert_eq!(
        trace_ellis(3.0, 4.0, 0.0, settings).status,
        RayStatus::Invalid
    );
    let limited = trace_ellis(
        3.0,
        1.0,
        -0.9_f64.sqrt(),
        TraceSettings {
            max_steps: 10,
            ..settings
        },
    );
    assert_eq!(limited.status, RayStatus::Unresolved);
}
#[test]
fn physical_helpers_match_reference_values_and_validate_inputs() {
    near(physics::energy_scale_j(1.0) / 1e44, 1.21025556434, 1e-10);
    near(
        physics::power_law_viscosity(0.8, 1.6, 100.0).unwrap(),
        12.6791455397,
        1e-9,
    );
    near(
        physics::ideal_muzzle_speed(960000.0, 1200.0).unwrap(),
        40.0,
        1e-12,
    );
    near(
        physics::tof_distance(physics::C, 4.0 / physics::C).unwrap(),
        2.0,
        1e-12,
    );
    assert!(physics::ideal_muzzle_speed(-1.0, 1200.0).is_err());
}

#[test]
fn cancellation_during_opening_preserves_aperture_and_does_not_refund_dose() {
    let mut c = fast_config();
    c.portal.opening_s = 1.0;
    let mut sim = Simulation::new(c).unwrap();
    sim.step(&[Command::Fire]);
    for _ in 0..500 {
        let s = sim.snapshot();
        if s.state == State::Opening && s.aperture > 0.3 {
            break;
        }
        sim.step(&[]);
    }
    let before = sim.snapshot();
    assert_eq!(before.state, State::Opening);
    sim.step(&[Command::Cancel]);
    let after = sim.snapshot();
    assert_eq!(after.state, State::Collapsing);
    assert!(after.aperture <= before.aperture + 1e-10);
    near(after.fluid_ml, 105.0, 1e-8);
}
#[test]
fn misses_and_unstable_numeric_parameters_do_not_open_portals() {
    for (which, expected) in [
        (0, Reason::FlightExpired),
        (1, Reason::OutsideWall),
        (2, Reason::GroundImpact),
        (3, Reason::NumericalInstability),
    ] {
        let mut c = fast_config();
        match which {
            0 => c.simulation.max_flight_s = 0.01,
            1 => c.world.aim = Vec3::new(1.0, 0.0, 1.0),
            2 => c.world.aim = Vec3::new(0.0, -1.0, 0.1),
            _ => {
                c.fluid.shot_ml = 1e-6;
                c.fluid.density_kg_m3 = 1.0;
                c.fluid.muzzle_speed_m_s = 1000.0;
                c.fluid.drag_coefficient = 100.0;
                c.earth.air_density_kg_m3 = 100.0;
            }
        }
        let mut sim = Simulation::new(c).unwrap();
        let events = cycle(&mut sim);
        assert!(
            events
                .iter()
                .any(|e| matches!(e.kind,EventKind::ShotMissed{reason} if reason==expected)),
            "{which}: {events:?}"
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e.kind, EventKind::PortalOpened { .. }))
        );
        assert!(sim.snapshot().energy_j.is_finite());
    }
}
#[test]
fn physics_ticks_are_independent_of_presentation_rate() {
    let drive = |fps: u32| {
        let mut clock = FixedClock::new(1.0 / 240.0, 64).unwrap();
        let mut sim = Simulation::new(fast_config()).unwrap();
        let mut total = 0;
        for _ in 0..fps {
            let batch = clock.accumulate(1.0 / f64::from(fps)).unwrap();
            for _ in 0..batch.ticks {
                sim.step(if total == 0 { &[Command::Fire] } else { &[] });
                total += 1;
            }
        }
        sim.snapshot()
    };
    let a = drive(30);
    let b = drive(144);
    assert_eq!(a.tick, 240);
    assert_eq!(a.tick, b.tick);
    assert_eq!(a.state, b.state);
    near(a.energy_j, b.energy_j, 1e-8);
}

#[test]
fn first_order_covariance_and_impact_prediction_match_independent_references() {
    use portal_core::physics::{
        ballistics::predict_wall_impact,
        uncertainty::{central_jacobian, propagate},
    };
    let j = central_jacobian([2.0, 3.0], [1e-5, 1e-5], |x| {
        Ok([2.0 * x[0] + 3.0 * x[1], x[0] - x[1]])
    })
    .unwrap();
    near(j[0][0], 2.0, 1e-8);
    near(j[0][1], 3.0, 1e-8);
    let cov = propagate(j, [[1.0, 0.5], [0.5, 4.0]]).unwrap();
    near(cov[0][0], 46.0, 1e-6);
    near(cov[1][1], 4.0, 1e-6);
    let mut c = Config::default();
    c.fluid.drag_coefficient = 0.0;
    let (time, hit) = predict_wall_impact(&c, Vec3::Z, 40.0).unwrap();
    near(time, 0.1, 1e-8);
    near(hit.position.y, 1.3 - 0.5 * 9.80665 * 0.1_f64.powi(2), 1e-8);
}

#[test]
fn ellis_reference_converges_with_step_and_distant_cutoff_away_from_critical_ray() {
    let j = 0.5_f64;
    let p = -(1.0 - j * j / 10.0).sqrt();
    let base = trace_ellis(
        3.0,
        j,
        p,
        TraceSettings {
            step: 0.02,
            cutoff: 40.0,
            max_steps: 20000,
        },
    );
    let fine = trace_ellis(
        3.0,
        j,
        p,
        TraceSettings {
            step: 0.01,
            cutoff: 40.0,
            max_steps: 20000,
        },
    );
    let distant = trace_ellis(
        3.0,
        j,
        p,
        TraceSettings {
            step: 0.01,
            cutoff: 80.0,
            max_steps: 20000,
        },
    );
    assert_eq!(base.status, RayStatus::Destination);
    assert_eq!(base.status, distant.status);
    near(base.angle, fine.angle, 1e-5);
    near(fine.angle, distant.angle, 1e-5);
}
