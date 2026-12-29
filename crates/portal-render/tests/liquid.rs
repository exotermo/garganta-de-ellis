use portal_core::{
    Command, Config, Simulation, liquid_settings::LiquidSettings, math::Vec3, scene::SolidBox,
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
fn shot_wets_the_wall_as_a_spread_settled_film_that_drains_slowly() {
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
    let wall = portal_core::physics::ballistics::Wall::from_config(&c);
    assert_eq!(f.particles.len(), c.render.liquid.particles_per_shot);
    let (mut lo, mut hi) = (Vec3::new(1e9, 1e9, 0.0), Vec3::new(-1e9, -1e9, 0.0));
    for p in &f.particles {
        let film = p.film.expect("every particle wets the wall");
        assert_eq!(film.surface, portal_core::scene::Surface::TargetWall);
        assert!(p.settled);
        let q = p.position - wall.center;
        let gap = q.dot(film.normal);
        assert!(
            (gap - f.radius_m()).abs() < 0.03 * f.radius_m(),
            "on the face plane: {gap}"
        );
        lo = Vec3::new(lo.x.min(q.dot(wall.right)), lo.y.min(q.dot(wall.up)), 0.0);
        hi = Vec3::new(hi.x.max(q.dot(wall.right)), hi.y.max(q.dot(wall.up)), 0.0);
        // Power-law film drainage: about 1.5 cm/s downward on the vertical wall.
        assert!(
            p.velocity.y < 0.0 && p.velocity.y > -0.03,
            "{:?}",
            p.velocity
        );
    }
    // Spread by incompressibility into a disc of a few centimeters (Laan et al. ~5.8 cm).
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    assert!(
        (0.04..0.08).contains(&w) && (0.04..0.08).contains(&h),
        "{w} x {h}"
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
    );
    assert_eq!(v.z, 0.0);
    assert!((v - wall).length() < 1e-5, "{v:?}");
}
