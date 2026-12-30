use portal_core::{
    Command, Config, Simulation, liquid_settings::LiquidSettings, math::Vec3, scene::SolidBox,
    scene::Surface,
};
use portal_render::{Renderer, liquid::Fluid, liquid_surface};

fn world() -> Config {
    let mut c = Config::default();
    c.world.wall_solid = false;
    c.earth.air_density_kg_m3 = 0.0;
    c.earth.gravity_m_s2 = 0.0;
    c.world.ground_y_m = -10.0;
    c
}
#[test]
fn density_projection_reduces_compression_and_preserves_particles() {
    let c = world();
    let mut f = Fluid::new(LiquidSettings::default(), 0.02_f64.powi(3)).unwrap();
    for x in 0..4 {
        for y in 0..4 {
            for z in 0..4 {
                f.add(
                    Vec3::new(x as f64 * 0.012, 1.0 + y as f64 * 0.012, z as f64 * 0.012),
                    Vec3::ZERO,
                    0.0,
                )
                .unwrap();
            }
        }
    }
    let before = f.max_density_ratio();
    f.step(&c, 0.0, 1.0 / 480.0).unwrap();
    let after = f.max_density_ratio();
    assert!(after < before * 0.8, "density {before} -> {after}");
    assert_eq!(f.particles.len(), 64);
    assert!(
        f.particles
            .iter()
            .all(|p| p.position.is_finite() && p.velocity.is_finite())
    );
}
#[test]
fn symmetric_internal_forces_preserve_translation_and_bounded_lifecycle() {
    let c = world();
    let settings = LiquidSettings {
        max_particles: 16,
        particles_per_shot: 16,
        cohesion: 0.0,
        lifetime_s: 0.1,
        ..LiquidSettings::default()
    };
    let mut f = Fluid::new(settings, 0.02_f64.powi(3)).unwrap();
    f.add(Vec3::new(-0.005, 1.0, 0.0), Vec3::new(0.3, 0.0, 0.0), 0.0)
        .unwrap();
    f.add(Vec3::new(0.005, 1.0, 0.0), Vec3::new(0.3, 0.0, 0.0), 0.0)
        .unwrap();
    let dt = 1.0 / 480.0;
    f.step(&c, 0.0, dt).unwrap();
    let center = (f.particles[0].position + f.particles[1].position) * 0.5;
    assert!((center.x - 0.3 * dt).abs() < 1e-12);
    assert!((center.y - 1.0).abs() < 1e-12);
    for _ in 0..15 {
        f.add(Vec3::new(1.0, 1.0, 1.0), Vec3::ZERO, 0.0).unwrap();
    }
    assert_eq!(f.particles.len(), 16);
    assert_eq!(f.stats.budget_dropped, 1);
    for k in 1..=50 {
        f.step(&c, k as f64 * dt, dt).unwrap();
    }
    assert_eq!(f.particles.len(), 0);
    assert_eq!(f.stats.expired, 16);
    assert!(
        f.add(Vec3::new(f64::NAN, 0.0, 0.0), Vec3::ZERO, 0.0)
            .is_err()
    );
}
#[test]
fn particles_collide_with_thin_solid_and_ground() {
    let mut c = world();
    c.world.ground_y_m = 0.0;
    c.world.obstacles.push(SolidBox {
        id: "thin".into(),
        min_m: Vec3::new(-0.4, 0.0, 2.0),
        max_m: Vec3::new(0.4, 2.0, 2.001),
    });
    let mut f = Fluid::new(LiquidSettings::default(), 1e-6).unwrap();
    f.add(Vec3::new(0.0, 1.0, 1.99), Vec3::new(0.0, 0.0, 40.0), 0.0)
        .unwrap();
    f.add(Vec3::new(1.0, 0.001, 0.0), Vec3::new(0.0, -1.0, 0.0), 0.0)
        .unwrap();
    f.step(&c, 0.0, 1.0 / 480.0).unwrap();
    assert!(f.particles[0].position.z < 2.0);
    assert!(f.particles[0].velocity.z <= 0.0);
    assert!(f.particles[1].position.y >= f.radius_m() - 1e-12);
}
#[test]
fn surface_obeys_solid_depth_and_dielectric_material_limits() {
    assert!(
        (liquid_surface::fresnel(1.0, 1.333) - ((1.333 - 1.0_f64) / (1.333 + 1.0)).powi(2)).abs()
            < 1e-12
    );
    assert!(liquid_surface::fresnel(0.01, 1.333) > 0.9);
    assert_eq!(liquid_surface::transmittance(2.0, 0.0), 1.0);
    assert!(liquid_surface::transmittance(2.0, 1.0) < liquid_surface::transmittance(2.0, 0.1));
    let mut c = world();
    c.render.liquid.camera_position_m = Vec3::new(0.0, 1.0, 0.0);
    c.render.liquid.camera_target_m = Vec3::new(0.0, 1.0, 3.0);
    let mut f = Fluid::new(c.render.liquid.clone(), 0.02_f64.powi(3)).unwrap();
    f.add(Vec3::new(0.0, 1.0, 3.0), Vec3::ZERO, 0.0).unwrap();
    let visible = liquid_surface::render(&c, &f, 80, 60, false);
    assert!(visible.fluid_pixels > 0);
    assert!(
        visible
            .frame
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| p[3] == 255)
    );
    c.world.obstacles.push(SolidBox {
        id: "screen".into(),
        min_m: Vec3::new(-1.0, 0.0, 1.0),
        max_m: Vec3::new(1.0, 2.0, 1.1),
    });
    let hidden = liquid_surface::render(&c, &f, 80, 60, false);
    assert_eq!(hidden.fluid_pixels, 0);
}
#[test]
fn tick_driven_liquid_is_independent_of_render_schedule_and_reset_clears_it() {
    let mut c = Config::default();
    c.device.initial_energy_j = c.device.fire_threshold_j;
    c.render.liquid.particles_per_shot = 32;
    c.render.liquid.max_particles = 64;
    let mut sim = Simulation::new(c.clone()).unwrap();
    let mut a = Renderer::new(c.clone(), false);
    let mut b = Renderer::new(c, false);
    for i in 0..32 {
        let events = sim.step(if i == 0 { &[Command::Fire] } else { &[] });
        let s = sim.snapshot();
        a.observe(&s, &events).unwrap();
        b.observe(&s, &events).unwrap();
        if i % 3 == 0 {
            a.render(&s, false);
        }
    }
    assert_eq!(a.liquid.fluid.stats.emitted, 32);
    assert_eq!(a.liquid.fluid.stats.substeps, b.liquid.fluid.stats.substeps);
    for (a, b) in a
        .liquid
        .fluid
        .particles
        .iter()
        .zip(&b.liquid.fluid.particles)
    {
        assert_eq!(a.position, b.position);
        assert_eq!(a.velocity, b.velocity);
    }
    let s = sim.snapshot();
    assert_eq!(a.render(&s, true).rgba, b.render(&s, true).rgba);
    let before = a.liquid.fluid.stats.substeps;
    a.observe(&s, &[]).unwrap();
    assert_eq!(a.liquid.fluid.stats.substeps, before);
    assert_eq!(s.shots_fired, 1);
    assert!((s.fluid_ml - 105.0).abs() < 1e-9);
    a.reset_effects();
    assert!(a.liquid.fluid.particles.is_empty());
}
#[test]
fn shot_breaks_up_splashes_and_leaves_a_held_film_on_the_wall() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/handheld/co2.toml"
    );
    let mut c = Config::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    c.device.initial_energy_j = c.device.fire_threshold_j;
    let mut sim = Simulation::new(c.clone()).unwrap();
    let mut r = Renderer::new(c.clone(), false);
    for tick in 0..240 {
        let events = sim.step(if tick == 0 { &[Command::Fire] } else { &[] });
        r.observe(&sim.snapshot(), &events).unwrap();
    }
    let f = &r.liquid.fluid;
    let n = c.render.liquid.particles_per_shot;
    assert_eq!(f.stats.emitted, n as u64);
    // The 4 m shot passes the ~2.9 m intact core: every parcel is spray on arrival.
    assert_eq!(f.stats.broken_up, n as u64);
    assert!(f.stats.splashed > 0);
    // The opening takes in the film inside it; splash marks around it stay on the wall.
    assert!(
        f.stats.absorbed as usize * 3 > n,
        "absorbed {}",
        f.stats.absorbed
    );
    assert_eq!(f.particles.len() + f.stats.absorbed as usize, n);
    let wall = portal_core::physics::ballistics::Wall::from_config(&c);
    let s = sim.snapshot();
    let center = s.last_impact.unwrap().opening_center_m;
    let scale = s.aperture.sqrt();
    let slit = portal_render::rift::slit_width(&c.render.rift, s.aperture);
    let yield_thickness = c.fluid.yield_stress_pa / (c.fluid.density_kg_m3 * c.earth.gravity_m_s2);
    let mut on_ground = 0;
    for p in &f.particles {
        let Some(film) = p.film else { continue };
        if film.surface == Surface::Ground {
            on_ground += 1;
        }
        if film.surface != Surface::TargetWall {
            continue;
        }
        let q = p.position - center;
        let e = (q.dot(wall.right) / (0.7 * scale * slit)).powi(2)
            + (q.dot(wall.up) / (1.4 * scale)).powi(2);
        assert!(e > 1.0, "film left inside the open mouth");
        let gap = (p.position - wall.center).dot(film.normal) - f.radius_m();
        assert!((-1e-9..3.0 * f.spacing_m).contains(&gap), "gap {gap}");
        // Thinner than the yield thickness τ_y/(ρg) ≈ 5.1 mm, so the film holds still.
        assert!(p.thickness_m < yield_thickness);
        assert!(p.settled && p.velocity.length() < 1e-9, "{:?}", p.velocity);
        assert!(p.footprint_m >= f.radius_m());
    }
    assert!(on_ground > 0, "splash droplets land on the ground");
}
#[test]
fn a_wetting_parcel_is_drawn_as_a_sessile_cap_of_its_own_volume() {
    use portal_render::liquid::{Film, cap_height};
    let v = 3.9e-8;
    for a in [0.002, 0.0084, 0.02] {
        let h = cap_height(v, a);
        let volume = std::f64::consts::PI * h * (3.0 * a * a + h * h) / 6.0;
        assert!((volume - v).abs() < 1e-12 * v, "{a}: {volume}");
    }
    let mut f = Fluid::new(LiquidSettings::default(), v).unwrap();
    f.add(Vec3::new(0.0, 0.5, 0.0), Vec3::ZERO, 0.0).unwrap();
    let (center, radius, cap) = f.splat(&f.particles[0]);
    assert!(!cap && center == Vec3::new(0.0, 0.5, 0.0));
    assert!((radius - f.spacing_m * 0.95).abs() < 1e-15);
    let p = &mut f.particles[0];
    p.film = Some(Film {
        normal: Vec3::Y,
        plane_m: 0.5 - 0.48 * v.cbrt(),
        surface: Surface::Ground,
    });
    p.footprint_m = 0.0084;
    let (center, radius, cap) = f.splat(&f.particles[0]);
    let h = cap_height(v, 0.0084);
    // The cap stands h above the face and its base circle has the footprint radius.
    assert!(cap);
    assert!((center.y + radius - (0.5 - 0.48 * v.cbrt()) - h).abs() < 1e-12);
    let below = 0.5 - 0.48 * v.cbrt() - center.y;
    assert!((radius * radius - below * below - 0.0084 * 0.0084).abs() < 1e-12);
}
#[test]
fn herschel_bulkley_film_holds_below_the_yield_thickness_and_sags_above() {
    let mut c = Config::default();
    c.fluid.consistency_pa_sn = 6.0;
    c.fluid.flow_index = 0.45;
    c.fluid.yield_stress_pa = 60.0;
    let flow = portal_render::liquid::FilmFlow::from_config(&c, 0.0034);
    let wall = Vec3::new(0.0, 0.0, -1.0);
    assert_eq!(
        flow.drainage_at(wall, 0.004),
        Vec3::ZERO,
        "4 mm < 5.1 mm holds"
    );
    let delta: f64 = 0.008;
    let (n, k, rho, g, ty): (f64, f64, f64, f64, f64) = (0.45, 6.0, 1200.0, 9.80665, 60.0);
    let xi = ty / (rho * g * delta);
    let plug =
        n / (n + 1.0) * (rho * g / k).powf(1.0 / n) * (delta * (1.0 - xi)).powf((n + 1.0) / n);
    let expected = plug * (1.0 - (1.0 - xi) * n / (2.0 * n + 1.0));
    let u = flow.drainage_at(wall, delta);
    assert!(
        (u.y + expected).abs() < 1e-12 * expected,
        "{u:?} vs {expected}"
    );
    assert!((0.03..0.05).contains(&expected), "{expected}");
    // A held film stops within a tenth of a second: τ_y/γ̇ diverges as it slows.
    let mut v = Vec3::new(0.0, -0.2, 0.0);
    for _ in 0..24 {
        v = flow.velocity(wall, v, 1.0 / 240.0, 0.004);
    }
    assert!(v.length() < 1e-6, "{v:?}");
}
#[test]
fn breakup_and_splash_criteria_follow_reitz_pilch_erdman_and_mundo() {
    use portal_render::liquid::{Rheology, SPLASH_K, splash_fraction};
    let mut c = Config::default();
    let legacy = Rheology::from_config(&c);
    // The shear-thickening legacy gel (Oh ≈ 360) never breaks up nor splashes.
    assert!(legacy.breakup_length(38.78, 0.0053).is_none());
    assert!(
        legacy.splash_number(36.0, 0.0042) > SPLASH_K,
        "Mundo alone would splash"
    );
    assert!(legacy.ohnesorge(0.0042, 36.0 / 0.0042) > 1.0);
    assert_eq!(
        legacy.splash_share(36.0, 0.0042),
        0.0,
        "outside the fit: deposits"
    );
    c.fluid.consistency_pa_sn = 6.0;
    c.fluid.flow_index = 0.45;
    c.fluid.yield_stress_pa = 60.0;
    c.fluid.surface_tension_n_m = 0.06;
    let r = Rheology::from_config(&c);
    let d: f64 = 0.0053049;
    let core = r.breakup_length(38.78, d).expect("gas Weber 160 > 12.3");
    let expected = 10.0 * d * (1200.0_f64 / r.air_density).sqrt();
    assert!((core - expected).abs() < 1e-12 * expected);
    let mu = 60.0 / (36.0 / 0.0042) + 6.0 * (36.0_f64 / 0.0042).powf(-0.55);
    let k = (1200.0 * 36.0 * 36.0 * 0.0042 / 0.06_f64).sqrt()
        * (1200.0 * 36.0 * 0.0042 / mu).powf(0.25);
    assert!((r.splash_number(36.0, 0.0042) - k).abs() < 1e-9 * k);
    assert_eq!(splash_fraction(SPLASH_K), 0.0);
    assert!((0.33..0.35).contains(&splash_fraction(k)));
    assert_eq!(r.splash_share(36.0, 0.0042), splash_fraction(k));
    let half = (4.0 * std::f64::consts::PI / 4.12 * (r.air_density / 1200.0).sqrt() * 3f64.sqrt()
        / 6.0)
        .atan();
    assert!((r.spray_half_angle() - half).abs() < 1e-15);
    assert!(
        (1.5..1.7).contains(&half.to_degrees()),
        "{}",
        half.to_degrees()
    );
}
#[test]
fn film_drainage_follows_the_power_law_nusselt_velocity() {
    let c = Config::default();
    let flow = portal_render::liquid::FilmFlow::from_config(&c, 0.0034);
    let wall = flow.drainage(Vec3::new(0.0, 0.0, -1.0));
    let (n, k, rho, g): (f64, f64, f64, f64) = (1.6, 0.8, 1200.0, 9.80665);
    let expected =
        n / (2.0 * n + 1.0) * (rho * g / k).powf(1.0 / n) * 0.0034_f64.powf((n + 1.0) / n);
    assert!(
        (wall.y + expected).abs() < 1e-12 * expected,
        "{wall:?} vs {expected}"
    );
    assert!((0.013..0.017).contains(&expected));
    assert_eq!(
        flow.drainage(Vec3::Y),
        Vec3::ZERO,
        "a horizontal film does not drain"
    );
    // The tangential velocity relaxes toward drainage; the normal part is removed.
    let v = flow.velocity(
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(3.0, 0.0, 5.0),
        1.0 / 240.0,
        0.0034,
    );
    assert_eq!(v.z, 0.0);
    assert!((v - wall).length() < 1e-5, "{v:?}");
}
