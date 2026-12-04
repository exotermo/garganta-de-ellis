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
