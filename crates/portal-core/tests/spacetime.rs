use portal_core::{
    Command, Config, Simulation, State,
    physics::{C, G, energy_scale_j},
    player::Player,
    spacetime::{self, EMBED_CUTOFF, GRID_CELLS},
};
use std::f64::consts::PI;

fn traversal() -> Config {
    Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap()
}
fn rel(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance * b.abs(), "{a} != {b}");
}
/// Run from a trigger at tick zero until `until` holds; returns the simulation.
fn run_until(c: &Config, until: impl Fn(State) -> bool) -> Simulation {
    let mut sim = Simulation::new(c.clone()).unwrap();
    for tick in 0..40000 {
        sim.step(if tick == 0 { &[Command::Fire] } else { &[] });
        if until(sim.snapshot().state) {
            return sim;
        }
    }
    panic!("state not reached");
}

#[test]
fn uniform_sphere_potential_is_continuous_and_newtonian_outside() {
    let (m, r) = (75.0, 0.22);
    rel(spacetime::sphere_potential(m, r, r), -G * m / r, 1e-15);
    rel(
        spacetime::sphere_potential(m, r, r * (1.0 - 1e-9)),
        -G * m / r,
        1e-8,
    );
    // Centre of a uniform sphere: 1.5 times the surface value.
    rel(
        spacetime::sphere_potential(m, r, 0.0),
        -1.5 * G * m / r,
        1e-15,
    );
    rel(spacetime::sphere_potential(m, r, 2.0), -G * m / 2.0, 1e-15);
}

#[test]
fn ellis_throat_energy_matches_numerical_integral_and_violates_null_condition() {
    let b = 0.95;
    // ∫ρc² 4πr² dℓ with r²=ℓ²+b², ℓ=b tan u to cover the whole real line.
    let steps = 200000;
    let mut sum = 0.0;
    for k in 0..steps {
        let u = -PI / 2.0 + PI * (k as f64 + 0.5) / steps as f64;
        let l = b * u.tan();
        let r = (l * l + b * b).sqrt();
        let dl = b / u.cos().powi(2) * PI / steps as f64;
        sum += spacetime::ellis_energy_density(b, r) * 4.0 * PI * r * r * dl;
    }
    let closed = spacetime::ellis_proper_energy(b);
    rel(sum, closed, 1e-9);
    rel(closed, -PI / 2.0 * energy_scale_j(b), 1e-15);
    let rho = spacetime::ellis_energy_density(b, b);
    rel(rho, -C.powi(4) / (8.0 * PI * G * b * b), 1e-15);
    // p_r equals ρc² (a tension): ρc²+p_r = 2ρc² < 0.
    assert!(2.0 * rho < 0.0);
}

#[test]
fn embedding_is_b_arccosh_relative_to_the_cutoff_ring() {
    let b = 0.95;
    rel(
        spacetime::embedding_height(b, b),
        -b * EMBED_CUTOFF.acosh(),
        1e-15,
    );
    assert_eq!(spacetime::embedding_height(b, EMBED_CUTOFF * b), 0.0);
    assert_eq!(
        spacetime::embedding_height(b, 0.1),
        spacetime::embedding_height(b, b)
    );
    // Slope dz/dr = b/√(r²−b²): finite difference at r=2b gives 1/√3.
    let h = 1e-6;
    let slope = (spacetime::embedding_height(b, 2.0 * b + h)
        - spacetime::embedding_height(b, 2.0 * b - h))
        / (2.0 * h);
    rel(slope, 1.0 / 3f64.sqrt(), 1e-6);
    assert_eq!(spacetime::embedding_height(0.0, 1.0), 0.0);
}

#[test]
fn idle_view_has_body_and_device_wells_and_no_throat() {
    let c = traversal();
    let sim = Simulation::new(c.clone()).unwrap();
    let player = Player::new(&c).unwrap();
    let v = spacetime::view(&c, &sim.snapshot(), Some(&player));
    assert!(v.throats.is_empty());
    assert!(v.grid.embedding_m.iter().all(|&h| h == 0.0));
    assert_eq!(v.grid.potential.len(), GRID_CELLS * GRID_CELLS);
    let body = &v.sources[0];
    assert_eq!(body.name, "corpo");
    rel(body.mass_kg, 75.0, 1e-15);
    rel(body.schwarzschild_radius_m, 2.0 * G * 75.0 / (C * C), 1e-15);
    // A body at rest, centre 0.875 m above the floor: g h/c² plus a negligible device term.
    rel(
        body.clock_rate_offset,
        c.earth.gravity_m_s2 * 0.875 / (C * C),
        1e-9,
    );
    // The deepest weak-field cell is under the body, the heaviest source.
    let (deepest, _) = v
        .grid
        .potential
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .unwrap();
    let x = v.grid.x0_m + (deepest % GRID_CELLS) as f64 * v.grid.cell_m;
    let z = v.grid.z0_m + (deepest / GRID_CELLS) as f64 * v.grid.cell_m;
    let centre = body.position_m;
    assert!(((x - centre.x).powi(2) + (z - centre.z).powi(2)).sqrt() < 2.0 * v.grid.cell_m);
    // Real curvature from people and devices is ~1e-25: nothing is exaggerated in the data.
    assert!(v.grid.potential.iter().all(|p| p.abs() < 1e-24));
    rel(
        v.earth.rate_per_metre,
        c.earth.gravity_m_s2 / (C * C),
        1e-15,
    );
    // Before the shot, the close-up shows the device that holds the charge.
    assert_eq!(v.focus.as_ref().unwrap().source, "arma");
}

#[test]
fn dose_in_flight_carries_mass_field_energy_and_kinetic_dilation() {
    let c = traversal();
    let sim = run_until(&c, |s| s == State::InFlight);
    let s = sim.snapshot();
    let v = spacetime::view(&c, &s, None);
    let dose = v.sources.iter().find(|o| o.name == "dose").unwrap();
    let field = s.field_ledger.stored_j;
    assert!(field > 0.0);
    rel(
        dose.mass_kg,
        c.fluid.shot_ml * 1e-6 * c.fluid.density_kg_m3 + field / (C * C),
        1e-15,
    );
    rel(dose.field_energy_j, field, 1e-15);
    let speed2 = dose.velocity_m_s.dot(dose.velocity_m_s);
    // Motion dominates: −v²/2c² ≈ −8e-15 against g h/c² ≈ 1.6e-16.
    assert!(dose.clock_rate_offset < 0.0);
    rel(
        dose.clock_rate_offset,
        c.earth.gravity_m_s2 * (dose.position_m.y - c.world.ground_y_m) / (C * C)
            - speed2 / (2.0 * C * C),
        1e-6,
    );
    assert!(v.projectile_path.is_some());
    assert!(v.throats.is_empty());
    // The close-up follows the dose; the deepest cells are the four around its centre,
    // half a cell diagonal away.
    let focus = v.focus.as_ref().unwrap();
    assert_eq!(focus.source, "dose");
    assert_eq!(focus.potential.len(), spacetime::FOCUS_CELLS.pow(2));
    let deepest = focus.potential.iter().copied().fold(0.0, f64::min);
    let nearest = focus.cell_m * 0.5f64.sqrt();
    rel(
        deepest,
        spacetime::sphere_potential(dose.mass_kg, dose.radius_m, nearest) / (C * C),
        1e-12,
    );
}

#[test]
fn stable_pair_shows_both_ellis_throats_and_the_tiny_fictional_budget() {
    let c = traversal();
    let sim = run_until(&c, |s| s == State::Stable);
    let s = sim.snapshot();
    let v = spacetime::view(&c, &s, None);
    assert_eq!(v.throats.len(), 2);
    let b = c.render.throat_radius_m * s.aperture.sqrt();
    for t in &v.throats {
        assert!(t.on_map, "{} off the map", t.name);
        rel(t.throat_radius_m, b, 1e-15);
        rel(t.proper_energy_j, -PI * C.powi(4) * b / (2.0 * G), 1e-15);
        assert!(t.null_energy_sum_pa < 0.0);
        // Megajoules of fictional field against ~1e44 J of negative energy.
        assert!(t.budget_fraction > 0.0 && t.budget_fraction < 1e-30);
    }
    // Both funnels reach (nearly) the full depth in the cell closest to each centre.
    let deepest = v.grid.embedding_m.iter().copied().fold(0.0, f64::min);
    assert!(deepest <= -0.9 * b * EMBED_CUTOFF.acosh());
    assert!(deepest >= -b * EMBED_CUTOFF.acosh() - 1e-12);
    let funnels = v.grid.embedding_m.iter().filter(|&&h| h < -0.5 * b).count();
    assert!(funnels >= 2);
    // The deposited field now sits in the opening as a mass equivalent.
    let field = v.sources.iter().find(|o| o.name == "campo").unwrap();
    rel(field.mass_kg, s.field_ledger.stored_j / (C * C), 1e-15);
}

#[test]
fn map_bounds_follow_the_configuration_only() {
    let c = traversal();
    let a = spacetime::map_bounds(&c);
    let sim = run_until(&c, |s| s == State::InFlight);
    let v = spacetime::view(&c, &sim.snapshot(), None);
    assert_eq!((v.grid.x0_m, v.grid.z0_m, v.grid.cell_m), a);
    // Emitter, wall and the ALPHA/BETA exits fit on the map.
    let size = a.2 * GRID_CELLS as f64;
    for p in [c.world.emitter_m, c.world.wall_center_m] {
        assert!(p.x > a.0 && p.x < a.0 + size && p.z > a.1 && p.z < a.1 + size);
    }
}

#[test]
fn earth_well_matches_newtonian_limit_rotation_and_sphere_curvature() {
    use portal_core::math::Vec3;
    let c = traversal();
    let (m, r) = (c.earth.mass_kg, c.earth.radius_m);
    rel(
        spacetime::earth_potential(&c, Vec3::ZERO),
        -G * m / r,
        1e-15,
    );
    // One metre up gains GM/R² per kg, to first order: the gradient the ballistics integrates.
    let up = spacetime::earth_potential_difference(&c, Vec3::Y, Vec3::ZERO);
    rel(up, G * m / (r * r), 1e-6);
    // Ten metres along the floor rises by GM d²/(2R³): the tangent plane leaves the sphere.
    // The stable difference keeps full precision where subtracting two Φ loses ~1e-4.
    let side = spacetime::earth_potential_difference(&c, Vec3::new(10.0, 0.0, 0.0), Vec3::ZERO);
    rel(side, G * m * 100.0 / (2.0 * r.powi(3)), 1e-11);
    // At the equator the ground spins at ωR: −½ω²R².
    let mut equator = c.clone();
    equator.network.origin.latitude_degrees = 0.0;
    rel(
        spacetime::rotation_potential(&equator, Vec3::ZERO),
        -0.5 * (spacetime::EARTH_ROTATION_RAD_S * r).powi(2),
        1e-12,
    );
    let mut pole = c.clone();
    pole.network.origin.latitude_degrees = 90.0;
    assert!(spacetime::rotation_potential(&pole, Vec3::ZERO).abs() < 1e-6);
}

#[test]
fn view_puts_earth_on_the_map_clocks_and_shot_corrections() {
    let c = traversal();
    let sim = Simulation::new(c.clone()).unwrap();
    let player = Player::new(&c).unwrap();
    let v = spacetime::view(&c, &sim.snapshot(), Some(&player));
    let e = &v.earth;
    rel(
        e.schwarzschild_radius_m,
        2.0 * G * c.earth.mass_kg / (C * C),
        1e-15,
    );
    rel(
        e.surface_clock_vs_infinity,
        e.surface_potential + e.rotation_potential,
        1e-15,
    );
    // Surface clocks lose ~22 ms (60 µs per day) per year against distant ones.
    assert!(e.surface_clock_us_per_year < -21.0e3 && e.surface_clock_us_per_year > -23.0e3);
    // The planet's curvature across the floor dwarfs the body's own well.
    let body = &v.sources[0];
    assert!(e.map_curvature_span > 1e3 * body.surface_potential.abs());
    // The bowl bottoms out under the local origin, where the floor touches the sphere.
    let (lowest, _) = v
        .grid
        .earth_potential
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(b.1))
        .unwrap();
    let x = v.grid.x0_m + (lowest % GRID_CELLS) as f64 * v.grid.cell_m;
    let z = v.grid.z0_m + (lowest / GRID_CELLS) as f64 * v.grid.cell_m;
    assert!(x.hypot(z) < 1.5 * v.grid.cell_m, "bottom at {x}, {z}");
    // Against infinity every clock carries Earth's −7e-10; against the floor it is g h/c².
    assert!((body.clock_rate_vs_infinity - e.surface_clock_vs_infinity).abs() < 1e-15);
    // 1PN correction on the shot drop: 4GM/(Rc²)+v²/c² of a few-centimetre drop.
    rel(
        e.post_newtonian_relative,
        4.0 * G * c.earth.mass_kg / (c.earth.radius_m * C * C) + (40.0f64 / C).powi(2),
        1e-6,
    );
    assert!(e.shot_post_newtonian_m < 1e-9 && e.shot_post_newtonian_m > 0.0);
    assert!(e.light_sag_m < 1e-14);
    // Profile is continuous at the surface and 1.5× deeper at the centre.
    let at_surface = e
        .profile
        .iter()
        .find(|p| (p[0] - 1.0).abs() < 1e-12)
        .unwrap();
    rel(at_surface[1], e.surface_potential, 1e-12);
    rel(e.profile[0][1], 1.5 * e.surface_potential, 1e-12);
}

#[test]
fn stable_pair_reports_the_earth_potential_difference_between_mouths() {
    let c = traversal();
    let sim = run_until(&c, |s| s == State::Stable);
    let v = spacetime::view(&c, &sim.snapshot(), None);
    let pair = v.mouth_gravity.as_ref().unwrap();
    let (entry, exit) = (&v.throats[0], &v.throats[1]);
    // The subtraction of absolute potentials is only good to ~1e-4 here.
    rel(
        pair.delta_potential,
        exit.earth_potential - entry.earth_potential,
        1e-3,
    );
    rel(
        pair.clock_drift_s_per_day,
        pair.delta_potential * 86400.0,
        1e-15,
    );
    rel(
        pair.body_energy_j,
        c.player.mass_kg * pair.delta_potential * C * C,
        1e-12,
    );
    // Same height, 16 m apart along the floor: only the sphere's curvature separates them.
    let d2 =
        (exit.center_m.x - entry.center_m.x).powi(2) + (exit.center_m.z - entry.center_m.z).powi(2);
    let expected = G * c.earth.mass_kg / c.earth.radius_m.powi(3)
        * (exit.center_m.z.powi(2) - entry.center_m.z.powi(2))
        / 2.0
        / (C * C);
    assert!(d2 > 100.0);
    rel(pair.delta_potential, expected, 1e-6);
}
