use crate::{Frame, optics::OpticalMap};
use portal_core::{
    Config, DomainEvent, Result, Snapshot, State,
    liquid_settings::LiquidView,
    math::Vec3,
    physics::{
        ballistics::{Ballistics, Body},
        energy_scale_j,
    },
};

const CYAN: [u8; 3] = [66, 225, 205];
const MUTED: [u8; 3] = [89, 119, 137];
const WHITE: [u8; 3] = [210, 231, 235];
const AMBER: [u8; 3] = [248, 168, 78];
pub struct Renderer {
    device_display: bool,
    mouse_navigation: bool,
    touch_panel: Option<crate::touch::PanelState>,
    pub liquid: crate::liquid::LiquidEffects,
    view: LiquidView,
    config: Config,
    pub optics: Option<OpticalMap>,
    frame: Frame,
    logical: Frame,
    trajectory: Vec<Vec3>,
    trajectory_launch_s: f64,
}
fn preview(config: &Config, launch_s: f64) -> Vec<Vec3> {
    let model = Ballistics::from_config(config);
    let mut body = Body {
        position: config.world.emitter_m,
        velocity: config.world.aim.normalized().unwrap() * config.fluid.muzzle_speed_m_s,
    };
    let mut points = vec![body.position];
    let mut time = 0.0;
    for _ in 0..2400 {
        let h = config
            .simulation
            .step_s
            .min(config.simulation.max_flight_s - time);
        if h <= 0.0 || !model.step_is_resolved(body, h) {
            break;
        }
        if let Some(hit) =
            portal_core::scene::first_contact(config, &model, body, launch_s + time, h)
        {
            points.push(hit.body.position);
            break;
        }
        body = model.advance_at(body, h, launch_s + time);
        time += h;
        if !body.position.is_finite() {
            break;
        }
        points.push(body.position);
    }
    points
}
impl Renderer {
    pub fn new(config: Config, with_optics: bool) -> Self {
        let optics = with_optics.then(|| OpticalMap::build(&config.render));
        let trajectory = preview(&config, 0.0);
        let frame = Frame::new(config.render.width, config.render.height);
        Self {
            device_display: true,
            touch_panel: None,
            mouse_navigation: false,
            liquid: crate::liquid::LiquidEffects::new(&config),
            view: config.render.liquid.view,
            config,
            optics,
            frame,
            logical: Frame::new(320, 240),
            trajectory,
            trajectory_launch_s: 0.0,
        }
    }
    /// Feed every simulation tick, even when a frame is not rendered.
    pub fn observe(&mut self, s: &Snapshot, events: &[DomainEvent]) -> Result<()> {
        // Follow the handheld pose and propellant-derived speed of the simulation.
        self.config.world.emitter_m = s.device.emitter_m;
        self.config.world.aim = s.launch_direction;
        self.config.fluid.muzzle_speed_m_s = s.muzzle_speed_m_s;
        self.liquid.observe(&self.config, s, events)
    }
    /// Show or hide the handheld screen inset (only drawn when `handheld.enabled`).
    pub fn set_device_display(&mut self, visible: bool) {
        self.device_display = visible;
    }
    pub fn device_display(&self) -> bool {
        self.device_display
    }
    /// Handheld screen for the last observed state, at `handheld.display_px`.
    pub fn device_frame(&self, s: &Snapshot) -> Frame {
        crate::device_display::draw(&self.config, s)
    }
    pub fn cycle_view(&mut self) {
        self.view = match self.view {
            LiquidView::Hud => LiquidView::Surface,
            LiquidView::Surface => LiquidView::Particles,
            LiquidView::Particles => LiquidView::Hud,
        };
    }
    pub fn set_view(&mut self, view: LiquidView) {
        self.view = view;
    }
    pub fn view(&self) -> LiquidView {
        self.view
    }
    pub fn set_touch_panel(&mut self, state: Option<crate::touch::PanelState>) {
        self.touch_panel = state;
    }
    pub fn set_mouse_navigation(&mut self, enabled: bool) {
        self.mouse_navigation = enabled;
    }
    /// Transparent text only. Desktop reconstructs the scene and fluid on the GPU.
    pub fn gpu_overlay(&mut self, s: &Snapshot, paused: bool) -> &Frame {
        self.gpu_overlay_with_player(s, paused, None)
    }
    pub fn gpu_overlay_with_player(
        &mut self,
        s: &Snapshot,
        paused: bool,
        player: Option<&portal_core::player::Player>,
    ) -> &Frame {
        self.frame.rgba.fill(0);
        self.frame.text(12, 12, "PORTAL / GPU", CYAN);
        self.frame.text(12, 28, s.state.label(), WHITE);
        if self.view == LiquidView::Hud {
            self.frame
                .text(12, 48, &format!("E {:.2} MJ", s.energy_j / 1e6), WHITE);
            self.frame
                .text(12, 64, &format!("FLUID {:.0} ML", s.fluid_ml), WHITE);
            self.frame.text(12, 80, &s.destination_name, CYAN);
            if let Some(plan) = &s.energy_plan {
                self.frame.text(
                    12,
                    96,
                    &format!(
                        "PLAN {:.2} MJ / {:.0} M",
                        plan.required_charge_j / 1e6,
                        plan.separation_chord_m
                    ),
                    WHITE,
                );
                self.frame.text(
                    12,
                    112,
                    if s.portal_pair.is_some() {
                        "ENTRY <-> EXIT LINKED"
                    } else if plan.permitted {
                        "VIRTUAL ANCHOR READY"
                    } else {
                        "DESTINATION / ENERGY BLOCKED"
                    },
                    CYAN,
                );
            }
        }
        if let Some(player) = player {
            self.frame.text(
                12,
                140,
                &format!(
                    "HUMAN {:.2} M / {:.0} KG",
                    player.height(&self.config),
                    self.config.player.mass_kg
                ),
                CYAN,
            );
            self.frame.text(
                12,
                156,
                &format!(
                    "SPEED {:.2} M/S / CROSSED {}",
                    player.velocity_m_s.length(),
                    player.traversals
                ),
                WHITE,
            );
            self.frame.text(
                12,
                172,
                &format!(
                    "POS {:.1} {:.1} {:.1}",
                    player.feet_m.x, player.feet_m.y, player.feet_m.z
                ),
                WHITE,
            );
            if let Some(reason) = player.blocked {
                self.frame.text(
                    12,
                    188,
                    &format!("BLOCKED: {reason:?}").to_uppercase(),
                    AMBER,
                );
            }
            self.frame.text(
                self.frame.width as i32 / 2 - 4,
                (f64::from(self.frame.height)
                    * if self.touch_panel.is_some() {
                        crate::touch::SCENE_FRACTION
                    } else {
                        1.0
                    }
                    * 0.5) as i32
                    - 4,
                "+",
                WHITE,
            );
        }
        self.frame.text(
            12,
            self.frame.height as i32 - 32,
            &format!("T {:.3}  N {}", s.time_s, self.liquid.fluid.particles.len()),
            CYAN,
        );
        self.frame.text(
            12,
            self.frame.height as i32 - 16,
            if paused {
                if self.touch_panel.is_some() {
                    "PAUSADO / TOQUE SEGUIR"
                } else {
                    "PAUSED / P:RESUME"
                }
            } else if self.touch_panel.is_some() {
                "TOQUE: MOVA / GIRE / DISPARE"
            } else if self.mouse_navigation {
                "ESQ:ANDAR DIR:ARRASTAR RODA:PASSO MEIO:DISPARAR ESC:PARAR"
            } else if player.is_some() {
                "WASD:MOVE SPACE:JUMP ENTER:FIRE"
            } else {
                "SPACE:FIRE  F:VIEW  P:PAUSE"
            },
            WHITE,
        );
        if let Some(panel) = self.touch_panel {
            crate::touch::draw(&mut self.frame, panel);
        }
        if self.config.handheld.enabled && self.device_display {
            let screen = self.device_frame(s);
            // Top-right corner, clear of the left HUD column and the bottom touch panel.
            let x0 = self.frame.width.saturating_sub(screen.width + 12);
            if screen.width + 12 <= self.frame.width && screen.height + 12 <= self.frame.height {
                for y in 0..screen.height {
                    let src = (y * screen.width * 4) as usize;
                    let dst = (((y + 12) * self.frame.width + x0) * 4) as usize;
                    self.frame.rgba[dst..dst + (screen.width * 4) as usize]
                        .copy_from_slice(&screen.rgba[src..src + (screen.width * 4) as usize]);
                }
            }
        }
        &self.frame
    }
    pub fn reset_effects(&mut self) {
        self.liquid = crate::liquid::LiquidEffects::new(&self.config);
    }
    pub fn render(&mut self, s: &Snapshot, paused: bool) -> &Frame {
        if self.view != LiquidView::Hud {
            self.frame = crate::liquid_surface::render(
                &self.config,
                &self.liquid.fluid,
                self.config.render.width,
                self.config.render.height,
                self.view == LiquidView::Particles,
            )
            .frame;
            self.frame.text(8, 8, "LIQUID / VISUAL MODEL", WHITE);
            self.frame.text(
                8,
                24,
                &format!(
                    "{}  N={}  T={:.2}",
                    s.state.label(),
                    self.liquid.fluid.particles.len(),
                    s.time_s
                ),
                CYAN,
            );
            self.frame.text(
                8,
                self.frame.height as i32 - 16,
                if paused {
                    "PAUSED / F:VIEW"
                } else {
                    "SPACE:FIRE  F:VIEW  P:PAUSE"
                },
                WHITE,
            );
            return &self.frame;
        }
        let launch = s.last_fire_assessment.as_ref().map_or(0.0, |a| a.time_s);
        if launch != self.trajectory_launch_s {
            self.trajectory = preview(&self.config, launch);
            self.trajectory_launch_s = launch;
        }
        let f = &mut self.logical;
        f.clear([7, 15, 24]);
        f.rect(0, 0, 320, 24, [12, 30, 41]);
        f.text(8, 8, "PORTAL / SIM", CYAN);
        f.text(
            192,
            8,
            s.state.label(),
            if s.state == State::Stable {
                CYAN
            } else {
                AMBER
            },
        );
        f.line(0, 25, 319, 25, [33, 68, 82]);
        f.text(8, 36, "ENERGY", MUTED);
        f.text(8, 49, &format!("{:05.2}", s.energy_j / 1e6), WHITE);
        f.text(8, 60, "MJ", MUTED);
        f.rect(8, 74, 70, 4, [25, 43, 56]);
        f.rect(8, 74, (70.0 * s.charge_fraction) as i32, 4, CYAN);
        f.text(8, 90, "FLUID", MUTED);
        f.text(8, 103, &format!("{:03.0} ML", s.fluid_ml), WHITE);
        f.rect(8, 116, 70, 4, [25, 43, 56]);
        f.rect(
            8,
            116,
            (70.0 * s.fluid_ml / self.config.fluid.capsule_ml).clamp(0.0, 70.0) as i32,
            4,
            AMBER,
        );
        f.text(8, 133, "TARGET", MUTED);
        f.text(
            8,
            146,
            &s.destination_name.chars().take(9).collect::<String>(),
            CYAN,
        );
        let distance = s.first_solid.as_ref().map(|hit| hit.distance_m);
        f.text(
            8,
            166,
            &distance.map_or_else(|| "-- M".into(), |value| format!("{value:.2} M")),
            WHITE,
        );
        f.text(
            8,
            178,
            if distance.is_some() {
                "SOLID SIM"
            } else {
                "NO TARGET"
            },
            MUTED,
        );
        // Main scene: a virtual test wall, artistic ellipse, and cached Ellis sky.
        f.rect(88, 31, 225, 158, [11, 23, 35]);
        for y in (35..189).step_by(16) {
            f.line(88, y, 312, y, [21, 37, 50]);
        }
        for x in (88..313).step_by(28) {
            f.line(x, 31, x, 188, [21, 37, 50]);
        }
        if self.config.render.liquid.enabled {
            let image =
                crate::liquid_surface::render(&self.config, &self.liquid.fluid, 225, 158, false)
                    .frame;
            for y in 0..158 {
                for x in 0..225 {
                    let i = (y * 225 + x) * 4;
                    f.pixel(
                        88 + x as i32,
                        31 + y as i32,
                        [image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]],
                    );
                }
            }
        }
        let cx = 200.0;
        let cy = 109.0;
        let radius = s.aperture.sqrt();
        let rx = 62.0 * radius;
        let ry = 72.0 * radius;
        if radius > 0.01 {
            for y in 32..188 {
                for x in 89..312 {
                    let dx = (f64::from(x) - cx) / rx;
                    let dy = (f64::from(y) - cy) / ry;
                    let d = dx * dx + dy * dy;
                    if d <= 1.0 {
                        let color = if d > 0.90 {
                            let pulse = 0.8 + 0.2 * (s.time_s * 7.0).sin();
                            [80, (230.0 * pulse) as u8, 210]
                        } else if let Some(map) = &self.optics {
                            let u = ((dx + 1.0) * 0.5 * f64::from(map.width)) as u32;
                            let v = ((dy + 1.0) * 0.5 * f64::from(map.height)) as u32;
                            map.color(u, v, s.destination)
                        } else {
                            [22, 80, 88]
                        };
                        f.pixel(x, y, color);
                    }
                }
            }
        } else {
            f.line(185, 109, 195, 109, MUTED);
            f.line(205, 109, 215, 109, MUTED);
            f.line(200, 94, 200, 104, MUTED);
            f.line(200, 114, 200, 124, MUTED);
            f.text(104, 45, "VIRTUAL TEST WALL", MUTED);
            f.text(
                112,
                156,
                if s.state == State::Charging {
                    "CHARGING..."
                } else if s.state == State::InFlight {
                    "TRACKING..."
                } else if s
                    .last_fire_assessment
                    .as_ref()
                    .is_some_and(|a| !a.permitted)
                {
                    "FIRE BLOCKED"
                } else {
                    "SPACE TO FIRE"
                },
                WHITE,
            );
        }
        if s.state == State::Stable {
            f.text(96, 34, &format!("STAB {:03.0}%", s.stability_percent), CYAN);
            f.rect(156, 152, 96, 23, [8, 22, 31]);
            f.text(164, 160, &format!("{:05.1} S", s.remaining_s), CYAN);
        }
        if s.state == State::InFlight {
            f.text(104, 45, &format!("FLIGHT {:04.2} S", s.flight_s), AMBER);
        }
        f.text(
            100,
            168,
            &format!(
                "T{:+.0}C RH{:.0}% W{:.1}",
                s.environment.temperature_c,
                s.environment.relative_humidity * 100.0,
                s.environment.wind_m_s.length()
            ),
            WHITE,
        );
        // Side elevation of the independent ballistic model.
        f.rect(88, 192, 225, 24, [10, 25, 35]);
        f.line(92, 213, 307, 213, [45, 66, 78]);
        let map_point = |p: Vec3| {
            (
                (96.0 + p.z * 44.0) as i32,
                (212.0 - (p.y - self.config.world.ground_y_m) * 10.0) as i32,
            )
        };
        for pair in self.trajectory.windows(2) {
            let (x0, y0) = map_point(pair[0]);
            let (x1, y1) = map_point(pair[1]);
            if (92..=307).contains(&x0)
                && (192..=213).contains(&y0)
                && (92..=307).contains(&x1)
                && (192..=213).contains(&y1)
            {
                f.line(x0, y0, x1, y1, MUTED);
            }
        }
        if let Some(body) = s.projectile {
            let (x, y) = map_point(body.position);
            f.rect(x - 1, y - 1, 3, 3, AMBER);
        }
        if let Some(hit) = s.last_impact {
            let (x, y) = map_point(hit.position);
            if (92..=307).contains(&x) && (192..=213).contains(&y) {
                f.rect(x - 1, y - 1, 3, 3, CYAN);
            }
        }
        f.text(8, 201, &format!("{:05.1}S", s.time_s), MUTED);
        f.line(0, 220, 319, 220, [33, 68, 82]);
        f.text(
            8,
            228,
            if paused {
                "PAUSED  P:RESUME  R:RESET"
            } else {
                "SPACE:FIRE  TAB:DEST  P:PAUSE"
            },
            MUTED,
        );
        // E* is the documented dimensional scale, never labelled as an opening cost.
        f.text(
            104,
            180,
            &format!(
                "E* {:.2E} J",
                energy_scale_j(self.config.render.throat_radius_m)
            ),
            MUTED,
        );
        let out = &mut self.frame;
        for y in 0..out.height {
            for x in 0..out.width {
                let src = ((y * 240 / out.height * 320 + x * 320 / out.width) * 4) as usize;
                let dst = ((y * out.width + x) * 4) as usize;
                out.rgba[dst..dst + 4].copy_from_slice(&f.rgba[src..src + 4]);
            }
        }
        out
    }
}
