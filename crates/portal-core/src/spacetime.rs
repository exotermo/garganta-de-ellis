//! Spacetime view of a snapshot (equations in docs/matematica/50-tecido-espaco-tempo).
//!
//! Three layers, all pure queries that never feed back into the simulation:
//! - Earth, the dominant source: its potential (and the rotating ground) sets every clock, its
//!   gradient is the gravity the ballistics already integrates (the Newtonian limit of g00), the
//!   sphere's curvature shows across the map, and the two mouths sit at different depths of it;
//! - weak field of linearized general relativity, g00=-(1+2Φ/c²), g_ij=(1-2Φ/c²)δ_ij, sourced by
//!   the simulated masses and by the mass equivalent E/c² of the fictional field energy;
//! - the hypothetical static Ellis throat of each open mouth: the stress-energy that Einstein's
//!   equations demand for it (negative energy density, null energy condition violated) and the
//!   embedding diagram of its equatorial slice, in true scale.
//!
//! Nothing here predicts that a portal can be built; the throat numbers say what it would cost.
use crate::{
    Config, Snapshot, State,
    math::Vec3,
    physics::{C, G, ballistics::Wall},
    player::Player,
};
use serde::Serialize;
use std::f64::consts::PI;

/// Grid edge, in cells, of the horizontal map sent to the viewer.
pub const GRID_CELLS: usize = 64;
/// Embedding diagrams are drawn relative to the areal radius `EMBED_CUTOFF·b`.
pub const EMBED_CUTOFF: f64 = 4.0;
/// Mouths farther than this from the device are reported but left off the map.
pub const MAP_REACH_M: f64 = 60.0;
/// Edge of the close-up window around the shot, and its cells.
pub const FOCUS_SIZE_M: f64 = 1.0;
pub const FOCUS_CELLS: usize = 32;
/// Earth's sidereal rotation rate (IERS), rad/s.
pub const EARTH_ROTATION_RAD_S: f64 = 7.292_115e-5;
pub const YEAR_S: f64 = 365.25 * 86400.0;
/// Orbital radii used as markers on the planet profile, m.
const ISS_RADIUS_M: f64 = 6.371e6 + 408e3;
const GPS_RADIUS_M: f64 = 26.5600e6;

#[derive(Debug, Clone, Serialize)]
pub struct Source {
    pub name: &'static str,
    pub position_m: Vec3,
    pub velocity_m_s: Vec3,
    /// Rest mass plus the mass equivalent of any fictional field energy it carries.
    pub mass_kg: f64,
    pub field_energy_j: f64,
    /// Uniform sphere of this radius stands in for the body.
    pub radius_m: f64,
    pub schwarzschild_radius_m: f64,
    /// Φ/c² at the surface of the equivalent sphere (dimensionless, negative).
    pub surface_potential: f64,
    /// Light deflection 4GM/(c²b) for a ray grazing the sphere (b = radius).
    pub grazing_deflection_rad: f64,
    /// Fractional clock rate against a clock at rest on the floor: g h/c² + Φ_others/c² − v²/2c².
    pub clock_rate_offset: f64,
    /// Fractional rate against a distant clock at rest: (Φ_Earth + Φ_rotation + Φ_others)/c² − v²/2c².
    pub clock_rate_vs_infinity: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Throat {
    pub name: &'static str,
    pub center_m: Vec3,
    pub normal: Vec3,
    pub on_map: bool,
    pub aperture: f64,
    /// b = render.throat_radius_m · √aperture.
    pub throat_radius_m: f64,
    /// ρc² at the throat, −c⁴/(8πG b²), J/m³.
    pub energy_density_j_m3: f64,
    /// p_r at the throat (a tension equal to ρc²), Pa.
    pub radial_pressure_pa: f64,
    /// p_t at the throat, +c⁴/(8πG b²), Pa.
    pub tangential_pressure_pa: f64,
    /// ρc² + p_r < 0: the null energy condition fails.
    pub null_energy_sum_pa: f64,
    /// ∫ρc² dV over the proper volume of both sides, −πc⁴b/(2G), J.
    pub proper_energy_j: f64,
    /// Fictional field energy stored by the simulation, J.
    pub field_budget_j: f64,
    /// field_budget / |proper_energy|.
    pub budget_fraction: f64,
    /// b·arccosh(EMBED_CUTOFF), depth of the throat below the r=EMBED_CUTOFF·b ring, m.
    pub embedding_depth_m: f64,
    /// Half width of the opening in its wall, for the map outline.
    pub half_width_m: f64,
    /// (Φ_Earth + Φ_rotation)/c² at the mouth centre.
    pub earth_potential: f64,
}

/// The two mouths sit at different depths of Earth's well (Frolov–Novikov).
#[derive(Debug, Clone, Serialize)]
pub struct MouthGravity {
    /// (Φ_exit − Φ_entry)/c², Earth and rotation.
    pub delta_potential: f64,
    /// Time the exit clock gains on the entry clock per day, s.
    pub clock_drift_s_per_day: f64,
    /// Energy the opening must absorb (positive) or supply for the avatar to cross, J.
    pub body_energy_j: f64,
    /// Same for the shot dose, J.
    pub dose_energy_j: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Earth {
    pub gravity_m_s2: f64,
    pub mass_kg: f64,
    pub radius_m: f64,
    /// Schwarzschild radius 2GM/c² of the planet, m.
    pub schwarzschild_radius_m: f64,
    /// −GM/(c²R) at the surface.
    pub surface_potential: f64,
    /// −½ω²(R cos φ)²/c² at the origin latitude: the ground moves with the rotation.
    pub rotation_potential: f64,
    pub origin_latitude_degrees: f64,
    /// Surface clock against a distant clock, (Φ+Φ_rot)/c², and the same in µs per year.
    pub surface_clock_vs_infinity: f64,
    pub surface_clock_us_per_year: f64,
    /// g/c², fractional clock rate gained per metre of height, 1/m.
    pub rate_per_metre: f64,
    /// Eye clock against feet clock for the avatar, g·eye_height/c².
    pub eye_over_feet: f64,
    /// Spread of Earth's Φ/c² over the floor of the map (sphere curvature), dimensionless.
    pub map_curvature_span: f64,
    /// Order of the first post-Newtonian correction to g for the shot, 4GM/(Rc²) + v²/c².
    pub post_newtonian_relative: f64,
    /// That correction applied to the shot's Newtonian drop, m.
    pub shot_post_newtonian_m: f64,
    /// Newtonian drop of the shot over the wall distance, m.
    pub shot_drop_m: f64,
    /// Sag of a light ray along the sight to the wall, g L²/c² (twice a slow particle), m.
    pub light_sag_m: f64,
    /// Φ/c² against r/R for a uniform-density Earth, from the centre to 5 R.
    pub profile: Vec<[f64; 2]>,
    /// (name, r/R, Φ/c²) reference points on the profile.
    pub markers: Vec<(&'static str, f64, f64)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Grid {
    /// World x and z of cell (0,0); rows run along +z, columns along +x.
    pub x0_m: f64,
    pub z0_m: f64,
    pub cell_m: f64,
    pub cells: usize,
    /// Weak-field Φ/c², row-major, sliced horizontally through each source.
    pub potential: Vec<f64>,
    /// Ellis embedding height in metres (≤ 0), zero outside EMBED_CUTOFF·b.
    pub embedding_m: Vec<f64>,
    /// Earth's Φ/c² on the floor minus its value at the map centre (sphere curvature).
    pub earth_potential: Vec<f64>,
}

/// Close-up of the shot alone: the dose in flight, otherwise the device holding the charge.
/// Its well is hundreds of times weaker than the body's, so the map cannot show it.
#[derive(Debug, Clone, Serialize)]
pub struct Focus {
    pub source: &'static str,
    /// Centre of the window, at the source; rows run along +z, columns along +x.
    pub center_m: Vec3,
    pub cell_m: f64,
    pub cells: usize,
    /// Φ/c² of this source only, horizontal slice through it.
    pub potential: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SpacetimeView {
    pub tick: u64,
    pub time_s: f64,
    pub state: &'static str,
    pub destination: String,
    pub sources: Vec<Source>,
    pub throats: Vec<Throat>,
    pub earth: Earth,
    pub grid: Grid,
    pub focus: Option<Focus>,
    pub mouth_gravity: Option<MouthGravity>,
    /// Position and velocity of the dose in flight.
    pub projectile_path: Option<[Vec3; 2]>,
    /// Ends of the target wall at its centre height, for the map outline.
    pub wall_m: [Vec3; 2],
}

/// Φ of a uniform sphere: −GM/r outside, −GM(3R²−r²)/(2R³) inside.
pub fn sphere_potential(mass_kg: f64, radius_m: f64, distance_m: f64) -> f64 {
    if distance_m >= radius_m {
        -G * mass_kg / distance_m
    } else {
        -G * mass_kg * (3.0 * radius_m * radius_m - distance_m * distance_m)
            / (2.0 * radius_m.powi(3))
    }
}
/// Earth's potential at a local point, uniform-density sphere centred at (0, −R, 0): the
/// same centre as the central ballistic model, with the local origin on the surface.
pub fn earth_potential(c: &Config, p: Vec3) -> f64 {
    let r = (p + Vec3::Y * c.earth.radius_m).length();
    sphere_potential(c.earth.mass_kg, c.earth.radius_m, r)
}
/// Φ_Earth(p) − Φ_Earth(q) without subtracting two ~6e7 J/kg values: outside the sphere,
/// GM(r_p²−r_q²)/(r_p r_q (r_p+r_q)), with r_p²−r_q² = |p|²−|q|² + 2R(p_y−q_y) exact.
pub fn earth_potential_difference(c: &Config, p: Vec3, q: Vec3) -> f64 {
    let radius = c.earth.radius_m;
    let (rp, rq) = (
        (p + Vec3::Y * radius).length(),
        (q + Vec3::Y * radius).length(),
    );
    if rp < radius || rq < radius {
        return earth_potential(c, p) - earth_potential(c, q);
    }
    let squares = p.dot(p) - q.dot(q) + 2.0 * radius * (p.y - q.y);
    G * c.earth.mass_kg * squares / (rp * rq * (rp + rq))
}
/// Same for the centrifugal term, with ρ² differences formed from local coordinates.
fn rotation_difference(c: &Config, p: Vec3, q: Vec3) -> f64 {
    let lat = c.network.origin.latitude_degrees.to_radians();
    let axis = Vec3::new(0.0, lat.sin(), lat.cos());
    let radius = c.earth.radius_m;
    // ρ² = |q|² − (q·a)² with q = p + R Y; expand so R² cancels exactly.
    let rho2 = |v: Vec3| {
        let axial = v.dot(axis);
        v.dot(v) + 2.0 * radius * v.y - axial * axial - 2.0 * radius * lat.sin() * axial
    };
    -0.5 * EARTH_ROTATION_RAD_S.powi(2) * (rho2(p) - rho2(q))
}
/// Centrifugal potential −½ω²ρ² of the rotating ground, ρ the distance to the spin axis.
/// The axis passes through Earth's centre along (0, sin φ, cos φ) in east-up-north axes.
pub fn rotation_potential(c: &Config, p: Vec3) -> f64 {
    let lat = c.network.origin.latitude_degrees.to_radians();
    let q = p + Vec3::Y * c.earth.radius_m;
    let axial = q.dot(Vec3::new(0.0, lat.sin(), lat.cos()));
    -0.5 * EARTH_ROTATION_RAD_S.powi(2) * (q.dot(q) - axial * axial).max(0.0)
}
fn earth_total(c: &Config, p: Vec3) -> f64 {
    earth_potential(c, p) + rotation_potential(c, p)
}

/// Height of the Ellis equatorial embedding, z(r)=b·arccosh(r/b), relative to r=cutoff·b.
pub fn embedding_height(throat_radius_m: f64, areal_radius_m: f64) -> f64 {
    let b = throat_radius_m;
    if b <= 0.0 || areal_radius_m >= EMBED_CUTOFF * b {
        return 0.0;
    }
    b * ((areal_radius_m.max(b) / b).acosh() - EMBED_CUTOFF.acosh())
}
/// ρc² of the Ellis throat at areal radius r: −c⁴b²/(8πG r⁴).
pub fn ellis_energy_density(throat_radius_m: f64, areal_radius_m: f64) -> f64 {
    -C.powi(4) * throat_radius_m.powi(2) / (8.0 * PI * G * areal_radius_m.powi(4))
}
/// ∫ρc² dV over the proper volume of both sides: −πc⁴b/(2G).
pub fn ellis_proper_energy(throat_radius_m: f64) -> f64 {
    -PI * C.powi(4) * throat_radius_m / (2.0 * G)
}

/// Fixed map bounds from the configuration, so the grid does not move with the player.
pub fn map_bounds(c: &Config) -> (f64, f64, f64) {
    let mut points = vec![
        c.world.emitter_m,
        c.world.wall_center_m,
        c.player.spawn_feet_m,
    ];
    if c.network.enabled {
        for i in 0..c.network.destinations.len() {
            let p = crate::network::exit(c, i).center_m;
            if (p - c.world.emitter_m).length() <= MAP_REACH_M {
                points.push(p);
            }
        }
    }
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for p in points {
        lo = (lo.0.min(p.x), lo.1.min(p.z));
        hi = (hi.0.max(p.x), hi.1.max(p.z));
    }
    let margin = 3.0 + EMBED_CUTOFF * c.render.throat_radius_m * 0.5;
    let size = ((hi.0 - lo.0).max(hi.1 - lo.1) + 2.0 * margin).max(10.0);
    let cx = 0.5 * (lo.0 + hi.0);
    let cz = 0.5 * (lo.1 + hi.1);
    (cx - 0.5 * size, cz - 0.5 * size, size / GRID_CELLS as f64)
}

fn source(
    name: &'static str,
    position_m: Vec3,
    velocity_m_s: Vec3,
    rest_kg: f64,
    field_energy_j: f64,
    radius_m: f64,
) -> Source {
    let mass_kg = rest_kg + field_energy_j / (C * C);
    Source {
        name,
        position_m,
        velocity_m_s,
        mass_kg,
        field_energy_j,
        radius_m,
        schwarzschild_radius_m: 2.0 * G * mass_kg / (C * C),
        surface_potential: sphere_potential(mass_kg, radius_m, radius_m) / (C * C),
        grazing_deflection_rad: 4.0 * G * mass_kg / (C * C * radius_m),
        clock_rate_offset: 0.0,
        clock_rate_vs_infinity: 0.0,
    }
}

/// Build the view. `player` is the first-person avatar when the desktop has one.
pub fn view(c: &Config, s: &Snapshot, player: Option<&Player>) -> SpacetimeView {
    let c2 = C * C;
    let mut sources = Vec::new();
    if let Some(p) = player {
        let half = 0.5 * c.player.height_m;
        sources.push(source(
            "corpo",
            p.feet_m + Vec3::Y * half,
            p.velocity_m_s,
            c.player.mass_kg,
            0.0,
            c.player.radius_m,
        ));
    }
    let fluid_kg = s.fluid_ml * 1e-6 * c.fluid.density_kg_m3;
    // The capacitor energy rides with the device until it is spent on a shot.
    sources.push(source(
        "arma",
        s.device.emitter_m - s.launch_direction.normalized().unwrap_or(Vec3::Z) * 0.2,
        Vec3::ZERO,
        c.propulsion.device_mass_kg + fluid_kg + s.propellant_kg,
        s.energy_j,
        0.12,
    ));
    // Deposited field energy travels in the dose, then stays in the opening until released.
    let field_j = s.field_ledger.stored_j;
    let dose_m3 = c.fluid.shot_ml * 1e-6;
    let dose_radius = (3.0 * dose_m3 / (4.0 * PI)).cbrt();
    let wall = Wall::from_config(c);
    let entry_center = s
        .portal_pair
        .as_ref()
        .map(|p| p.entry.center_m)
        .or(s.last_impact.map(|i| i.opening_center_m))
        .unwrap_or(c.world.wall_center_m);
    let mut projectile_path = None;
    if let Some(body) = s.projectile {
        sources.push(source(
            "dose",
            body.position,
            body.velocity,
            dose_m3 * c.fluid.density_kg_m3,
            field_j,
            dose_radius,
        ));
        projectile_path = Some([body.position, body.velocity]);
    } else if field_j > 0.0 {
        sources.push(source(
            "campo",
            entry_center,
            Vec3::ZERO,
            0.0,
            field_j,
            (c.portal.width_m * c.portal.height_m).sqrt() * 0.5 * s.aperture.max(1e-3).sqrt(),
        ));
    }
    // Clock rates against a floor clock: height in Earth's field, other sources, and motion.
    let g = c.earth.gravity_m_s2;
    for i in 0..sources.len() {
        let here = sources[i].position_m;
        let others: f64 = sources
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, o)| sphere_potential(o.mass_kg, o.radius_m, (o.position_m - here).length()))
            .sum();
        let v2 = sources[i].velocity_m_s.dot(sources[i].velocity_m_s);
        sources[i].clock_rate_offset =
            g * (here.y - c.world.ground_y_m) / c2 + others / c2 - v2 / (2.0 * c2);
        sources[i].clock_rate_vs_infinity = (earth_total(c, here) + others) / c2 - v2 / (2.0 * c2);
    }

    let open =
        matches!(s.state, State::Opening | State::Stable | State::Collapsing) && s.aperture > 0.0;
    let mut throats = Vec::new();
    if open {
        let b = c.render.throat_radius_m * s.aperture.sqrt();
        let (bx, bz, cell) = map_bounds(c);
        let size = cell * GRID_CELLS as f64;
        let inside = |p: Vec3| p.x >= bx && p.x <= bx + size && p.z >= bz && p.z <= bz + size;
        let mut mouths = vec![(
            "entrada",
            entry_center,
            s.portal_pair.as_ref().map_or(
                s.last_impact.map_or(wall.normal, |i| i.opening_normal),
                |p| p.entry.normal,
            ),
        )];
        if let Some(pair) = &s.portal_pair {
            mouths.push(("saida", pair.exit.center_m, pair.exit.normal));
        }
        let proper = ellis_proper_energy(b);
        let density = ellis_energy_density(b, b);
        for (name, center_m, normal) in mouths {
            throats.push(Throat {
                name,
                center_m,
                normal,
                on_map: inside(center_m),
                aperture: s.aperture,
                throat_radius_m: b,
                energy_density_j_m3: density,
                radial_pressure_pa: density,
                tangential_pressure_pa: -density,
                null_energy_sum_pa: 2.0 * density,
                proper_energy_j: proper,
                field_budget_j: field_j,
                budget_fraction: field_j / proper.abs(),
                embedding_depth_m: b * EMBED_CUTOFF.acosh(),
                half_width_m: 0.5 * c.portal.width_m * s.aperture.sqrt(),
                earth_potential: earth_total(c, center_m) / c2,
            });
        }
    }

    let mouth_gravity = (throats.len() == 2).then(|| {
        let (a, b) = (throats[0].center_m, throats[1].center_m);
        let delta_j_kg = earth_potential_difference(c, b, a) + rotation_difference(c, b, a);
        MouthGravity {
            delta_potential: delta_j_kg / c2,
            clock_drift_s_per_day: delta_j_kg / c2 * 86400.0,
            body_energy_j: c.player.mass_kg * delta_j_kg,
            dose_energy_j: dose_m3 * c.fluid.density_kg_m3 * delta_j_kg,
        }
    });
    let (x0, z0, cell) = map_bounds(c);
    let n = GRID_CELLS;
    let floor = |x: f64, z: f64| Vec3::new(x, c.world.ground_y_m, z);
    let half_map = 0.5 * cell * n as f64;
    let centre = floor(x0 + half_map, z0 + half_map);
    let mut earth_grid = vec![0.0; n * n];
    let mut potential = vec![0.0; n * n];
    let mut embedding_m = vec![0.0; n * n];
    for row in 0..n {
        for col in 0..n {
            let x = x0 + (col as f64 + 0.5) * cell;
            let z = z0 + (row as f64 + 0.5) * cell;
            let i = row * n + col;
            potential[i] = sources
                .iter()
                .map(|o| {
                    let d = ((o.position_m.x - x).powi(2) + (o.position_m.z - z).powi(2)).sqrt();
                    sphere_potential(o.mass_kg, o.radius_m, d)
                })
                .sum::<f64>()
                / c2;
            earth_grid[i] = earth_potential_difference(c, floor(x, z), centre) / c2;
            embedding_m[i] = throats
                .iter()
                .filter(|t| t.on_map)
                .map(|t| {
                    let d = ((t.center_m.x - x).powi(2) + (t.center_m.z - z).powi(2)).sqrt();
                    embedding_height(t.throat_radius_m, d)
                })
                .fold(0.0, f64::min);
        }
    }
    let focus = sources
        .iter()
        .find(|o| o.name == "dose")
        .or_else(|| sources.iter().find(|o| o.name == "arma"))
        .map(|o| {
            let cell = FOCUS_SIZE_M / FOCUS_CELLS as f64;
            let half = 0.5 * FOCUS_SIZE_M;
            let mut potential = Vec::with_capacity(FOCUS_CELLS * FOCUS_CELLS);
            for row in 0..FOCUS_CELLS {
                for col in 0..FOCUS_CELLS {
                    let dx = -half + (col as f64 + 0.5) * cell;
                    let dz = -half + (row as f64 + 0.5) * cell;
                    let d = (dx * dx + dz * dz).sqrt();
                    potential.push(sphere_potential(o.mass_kg, o.radius_m, d) / c2);
                }
            }
            Focus {
                source: o.name,
                center_m: o.position_m,
                cell_m: cell,
                cells: FOCUS_CELLS,
                potential,
            }
        });
    let (span_lo, span_hi) = earth_grid
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    let gm = G * c.earth.mass_kg;
    let radius = c.earth.radius_m;
    let surface = -gm / (c2 * radius);
    let rotation = rotation_potential(c, Vec3::ZERO) / c2;
    let sight = c.world.wall_center_m - c.world.emitter_m;
    let speed = s.muzzle_speed_m_s.max(1e-9);
    let flight = (sight.x * sight.x + sight.z * sight.z).sqrt() / speed;
    let drop = 0.5 * g * flight * flight;
    let post_newtonian = 4.0 * gm / (radius * c2) + speed * speed / c2;
    let profile = (0..=100)
        .map(|k| {
            let x = k as f64 * 0.05;
            [
                x,
                sphere_potential(c.earth.mass_kg, radius, x * radius) / c2,
            ]
        })
        .collect();
    let markers = vec![
        (
            "centro",
            0.0,
            sphere_potential(c.earth.mass_kg, radius, 0.0) / c2,
        ),
        ("superficie", 1.0, surface),
        ("ISS", ISS_RADIUS_M / radius, -gm / (c2 * ISS_RADIUS_M)),
        ("GPS", GPS_RADIUS_M / radius, -gm / (c2 * GPS_RADIUS_M)),
    ];
    let earth = Earth {
        gravity_m_s2: g,
        mass_kg: c.earth.mass_kg,
        radius_m: radius,
        schwarzschild_radius_m: 2.0 * gm / c2,
        surface_potential: surface,
        rotation_potential: rotation,
        origin_latitude_degrees: c.network.origin.latitude_degrees,
        surface_clock_vs_infinity: surface + rotation,
        surface_clock_us_per_year: (surface + rotation) * YEAR_S * 1e6,
        rate_per_metre: g / c2,
        eye_over_feet: g * c.player.eye_height_m / c2,
        map_curvature_span: span_hi - span_lo,
        post_newtonian_relative: post_newtonian,
        shot_post_newtonian_m: post_newtonian * drop,
        shot_drop_m: drop,
        light_sag_m: g * sight.dot(sight) / c2,
        profile,
        markers,
    };
    SpacetimeView {
        tick: s.tick,
        time_s: s.time_s,
        state: s.state.label(),
        destination: s.destination_name.clone(),
        sources,
        throats,
        earth,
        grid: Grid {
            x0_m: x0,
            z0_m: z0,
            cell_m: cell,
            cells: n,
            potential,
            embedding_m,
            earth_potential: earth_grid,
        },
        focus,
        mouth_gravity,
        projectile_path,
        wall_m: [
            c.world.wall_center_m - wall.right * (0.5 * c.world.wall_width_m),
            c.world.wall_center_m + wall.right * (0.5 * c.world.wall_width_m),
        ],
    }
}
