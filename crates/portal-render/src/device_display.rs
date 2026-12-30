//! 300×300 handheld screen: rangefinder zones, fire-control correction, real launch
//! energy, fictional field charge and navigation. ASCII text only (8×8 font).
use crate::Frame;
use portal_core::{
    Config, Snapshot, State,
    handheld::{self, SurfaceScan},
    propulsion::PropulsionKind,
    scene::Surface,
};

const BG: [u8; 3] = [6, 14, 20];
const PANEL: [u8; 3] = [12, 28, 38];
const LINE: [u8; 3] = [33, 68, 82];
const CYAN: [u8; 3] = [66, 225, 205];
const MUTED: [u8; 3] = [96, 126, 142];
const WHITE: [u8; 3] = [214, 233, 237];
const AMBER: [u8; 3] = [248, 168, 78];
const RED: [u8; 3] = [240, 92, 82];
/// Logical layout edge; other `display_px` sizes are a nearest-neighbour scale of it.
pub const LAYOUT_PX: u32 = 300;

fn surface_label(c: &Config, surface: Surface) -> String {
    match surface {
        Surface::TargetWall => "PAREDE ALVO".into(),
        Surface::Ground => "CHAO".into(),
        Surface::Obstacle { index } => format!(
            "OBST {}",
            c.world.obstacles[index]
                .id
                .to_uppercase()
                .chars()
                .take(12)
                .collect::<String>()
        ),
        Surface::OutsideWall => "FORA DA PAREDE".into(),
    }
}
fn bar(f: &mut Frame, x: i32, y: i32, w: i32, fraction: f64, color: [u8; 3]) {
    f.rect(x, y, w, 4, [25, 43, 56]);
    f.rect(
        x,
        y,
        (f64::from(w) * fraction.clamp(0.0, 1.0)) as i32,
        4,
        color,
    );
}
fn zones(f: &mut Frame, c: &Config, scan: &SurfaceScan, x: i32, y: i32, size: i32) {
    let n = c.handheld.scan_zones as i32;
    let cell = size / n;
    let max = c.handheld.rangefinder_max_m;
    for z in &scan.zones {
        let (cx, cy) = (x + z.column as i32 * cell, y + z.row as i32 * cell);
        let color = match &z.hit {
            None => [30, 34, 40],
            Some(hit) => {
                // Near is warm, far is cool; the logarithm spreads 0.25..40 m.
                let q =
                    ((hit.distance_m.max(0.05) / 0.25).ln() / (max / 0.25).ln()).clamp(0.0, 1.0);
                [
                    (240.0 - 190.0 * q) as u8,
                    (120.0 + 60.0 * q) as u8,
                    (60.0 + 170.0 * q) as u8,
                ]
            }
        };
        f.rect(cx + 1, cy + 1, cell - 2, cell - 2, color);
        if z.hit
            .as_ref()
            .is_some_and(|h| h.surface == Surface::TargetWall)
        {
            f.line(cx + 1, cy + 1, cx + cell - 2, cy + 1, CYAN);
        }
    }
    f.line(x, y, x + size, y, LINE);
    f.line(x, y + size, x + size, y + size, LINE);
    f.line(x, y, x, y + size, LINE);
    f.line(x + size, y, x + size, y + size, LINE);
}
/// Draw the device screen for one snapshot. `c` is the effective simulation config.
pub fn draw(c: &Config, s: &Snapshot) -> Frame {
    let mut f = Frame::new(LAYOUT_PX, LAYOUT_PX);
    f.clear(BG);
    f.rect(0, 0, 300, 18, PANEL);
    f.text(6, 5, "PORTAL / MAO", CYAN);
    let state_color = match s.state {
        State::Stable => CYAN,
        State::Idle => WHITE,
        _ => AMBER,
    };
    f.text(
        294 - 8 * s.state.label().len() as i32,
        5,
        s.state.label(),
        state_color,
    );

    // Rangefinder: centre reading, surface class and the multi-zone grid.
    f.text(6, 24, "TELEMETRO", MUTED);
    match &s.first_solid {
        Some(hit) if hit.distance_m <= c.handheld.rangefinder_max_m => {
            f.text_scaled(6, 36, &format!("{:.2} M", hit.distance_m), WHITE, 2);
            f.text(6, 56, &surface_label(c, hit.surface), CYAN);
        }
        _ => {
            f.text_scaled(6, 36, "--.-- M", MUTED, 2);
            f.text(6, 56, "SEM SUPERFICIE", AMBER);
        }
    }
    let accepted = s
        .first_solid
        .as_ref()
        .is_some_and(|hit| portal_core::opening::accepts(c, hit.surface));
    let any = c.portal.surfaces == portal_core::opening::PortalSurfaces::Any;
    if let Some(scan) = &s.scan {
        zones(&mut f, c, scan, 6, 70, 76);
        f.text(
            6,
            150,
            if scan.portal_adjusted {
                "PORTAL AJUSTADO"
            } else if scan.portal_fits {
                "PORTAL CABE"
            } else if scan.uniform_target_wall {
                "BORDA PROXIMA"
            } else if accepted {
                "NAO CABE AQUI"
            } else if any {
                "SUPERFICIE RECUSADA"
            } else {
                "NAO E PAREDE"
            },
            if scan.portal_fits { CYAN } else { AMBER },
        );
        if let Some(near) = scan.nearest_m {
            f.text(6, 162, &format!("PERTO {near:.2} M"), MUTED);
        }
        if scan.portal_fits {
            f.text(
                6,
                174,
                if scan.body_fits {
                    "CORPO PASSA"
                } else {
                    "CORPO NAO PASSA"
                },
                if scan.body_fits { CYAN } else { AMBER },
            );
        }
    }

    // Fire control: reticle with the launch offset relative to the sight line.
    let (rx, ry, rs) = (100, 24, 90);
    f.rect(rx, ry, rs, rs, PANEL);
    let (mx, my) = (rx + rs / 2, ry + rs / 2);
    f.line(rx + 6, my, rx + rs - 6, my, LINE);
    f.line(mx, ry + 6, mx, ry + rs - 6, LINE);
    match &s.fire_solution {
        Some(sol) => {
            // 1 px per 0.1°, clamped to the reticle.
            let px = |rad: f64| (rad.to_degrees() * 10.0).clamp(-40.0, 40.0) as i32;
            let (dx, dy) = (mx + px(sol.azimuth_rad), my - px(sol.elevation_rad));
            f.rect(
                dx - 2,
                dy - 2,
                5,
                5,
                if sol.converged { CYAN } else { AMBER },
            );
            f.text(rx + 98, 26, "AJUSTE", MUTED);
            f.text(
                rx + 98,
                38,
                &format!("EL {:+.2}", sol.elevation_rad.to_degrees()),
                WHITE,
            );
            f.text(
                rx + 98,
                50,
                &format!("AZ {:+.2}", sol.azimuth_rad.to_degrees()),
                WHITE,
            );
            f.text(rx + 98, 62, &format!("VOO {:.2}S", sol.flight_s), WHITE);
            f.text(
                rx + 98,
                74,
                &format!("ERR {:.1}MM", sol.miss_m * 1e3),
                WHITE,
            );
            f.text(
                rx + 98,
                90,
                if sol.converged { "TRAVADO" } else { "INSTAVEL" },
                if sol.converged { CYAN } else { AMBER },
            );
            if sol.levelled {
                f.text(rx + 98, 102, "NIVEL SAIDA", MUTED);
            }
        }
        None => {
            f.text(rx + 98, 26, "AJUSTE", MUTED);
            f.text(rx + 98, 38, "SEM ALVO", AMBER);
            f.text(rx + 98, 50, "MIRA LIVRE", MUTED);
        }
    }

    // Real launch energy, separated from the fictional field.
    f.line(100, 120, 294, 120, LINE);
    f.text(100, 126, "DISPARO REAL", MUTED);
    match &s.shot_plan {
        Some(shot) => {
            match shot.kind {
                PropulsionKind::Co2 => {
                    f.text(
                        100,
                        138,
                        &format!(
                            "CO2 {:.2}MPA {:.1}G",
                            shot.source_pressure_pa / 1e6,
                            s.propellant_kg * 1e3
                        ),
                        WHITE,
                    );
                    bar(
                        &mut f,
                        100,
                        148,
                        194,
                        s.propellant_kg / (c.propulsion.cartridge_g * 1e-3).max(1e-12),
                        AMBER,
                    );
                }
                PropulsionKind::Spring => {
                    f.text(100, 138, &format!("MOLA {:.1} J", shot.input_work_j), WHITE);
                }
                PropulsionKind::Fixed => f.text(100, 138, "VELOCIDADE FIXA", WHITE),
            }
            f.text(
                100,
                156,
                &format!(
                    "V {:.1}M/S EK {:.1}J",
                    shot.muzzle_speed_m_s, shot.kinetic_j
                ),
                WHITE,
            );
            f.text(
                100,
                168,
                &format!(
                    "RECUO {:.2}NS {:.2}M/S",
                    shot.recoil_impulse_n_s, shot.recoil_speed_m_s
                ),
                MUTED,
            );
            if let Some(n) = shot.propellant_shots {
                f.text(100, 180, &format!("CARGAS DE GAS {n}"), MUTED);
            }
        }
        None => f.text(100, 138, "PROPELENTE VAZIO", RED),
    }

    // Fluid and fictional field charge.
    f.line(6, 194, 294, 194, LINE);
    f.text(
        6,
        200,
        &format!("FLUIDO {:.0}/{:.0} ML", s.fluid_ml, c.fluid.capsule_ml),
        WHITE,
    );
    bar(&mut f, 6, 210, 140, s.fluid_ml / c.fluid.capsule_ml, AMBER);
    let target = s
        .energy_plan
        .as_ref()
        .map_or(c.device.fire_threshold_j, |p| p.required_charge_j);
    f.text(
        154,
        200,
        &format!("CAMPO {:.1}/{:.1}MJ", s.energy_j / 1e6, target / 1e6),
        WHITE,
    );
    bar(&mut f, 154, 210, 140, s.charge_fraction, CYAN);
    f.text(154, 218, "FICTICIO", MUTED);

    // Navigation to the selected exit anchor.
    f.line(6, 232, 294, 232, LINE);
    match handheld::navigation(c, s.device, s.destination) {
        Some(nav) => {
            f.text(
                6,
                238,
                &format!(
                    "DEST {} {:.1}M",
                    nav.name.chars().take(10).collect::<String>(),
                    nav.distance_m
                ),
                CYAN,
            );
            f.text(
                6,
                250,
                &format!(
                    "RUMO {:+.0} DH {:+.1}M",
                    nav.bearing_rad.to_degrees(),
                    nav.height_difference_m
                ),
                WHITE,
            );
            // Compass arrow: up is the sight direction.
            let (cx, cy, r) = (270.0, 250.0, 12.0);
            let (sin, cos) = nav.bearing_rad.sin_cos();
            f.line(
                cx as i32,
                cy as i32,
                (cx + r * sin) as i32,
                (cy - r * cos) as i32,
                CYAN,
            );
            f.rect(
                (cx + r * sin) as i32 - 1,
                (cy - r * cos) as i32 - 1,
                3,
                3,
                CYAN,
            );
        }
        None => f.text(6, 238, &format!("DEST {}", s.destination_name), CYAN),
    }

    // Status: first blocking reason of the last fire check, or readiness.
    f.rect(0, 272, 300, 28, PANEL);
    // Live pure check (no consumption): network/destination first, then the firing envelope.
    let live = (s.state == State::Idle)
        .then(|| portal_core::firing::assess(c, s.time_s).ok())
        .flatten();
    let plan_reason = s
        .energy_plan
        .as_ref()
        .and_then(|p| p.reasons.first().copied());
    let reason = plan_reason.or_else(|| live.as_ref().and_then(|a| a.reasons.first().copied()));
    let enforced = plan_reason.is_some() || live.as_ref().is_some_and(|a| a.policy_enabled);
    let (status, color) = if s.shot_plan.is_none() {
        ("SEM PROPELENTE".to_string(), RED)
    } else if s.state == State::Idle {
        match reason {
            Some(r) => (
                format!("{} {r:?}", if enforced { "BLOQ" } else { "AVISO" }).to_uppercase(),
                if enforced { RED } else { AMBER },
            ),
            None if s.fire_solution.as_ref().is_some_and(|f| f.converged) => {
                ("PRONTO / DISPARAR".into(), CYAN)
            }
            None if any => ("MIRE EM UMA SUPERFICIE".into(), WHITE),
            None => ("MIRE NA PAREDE ALVO".into(), WHITE),
        }
    } else {
        (s.state.label().to_string(), state_color)
    };
    f.text(6, 282, &status.chars().take(36).collect::<String>(), color);
    if c.handheld.display_px == LAYOUT_PX {
        return f;
    }
    let size = c.handheld.display_px;
    let mut out = Frame::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let src = (((y * LAYOUT_PX / size) * LAYOUT_PX + x * LAYOUT_PX / size) * 4) as usize;
            let dst = ((y * size + x) * 4) as usize;
            out.rgba[dst..dst + 4].copy_from_slice(&f.rgba[src..src + 4]);
        }
    }
    out
}
