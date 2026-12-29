//! Development timing of the visual liquid on this PC; not a homologation of the target device.
//! Run: bash scripts/cargo.sh test --release -p portal-render --test liquid_perf -- --ignored --nocapture
use portal_core::{Command, Config, Simulation};
use portal_render::Renderer;
use std::time::Instant;

#[test]
#[ignore = "timing on this machine; run explicitly in --release"]
fn handheld_shot_liquid_frame_cost() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/handheld/co2.toml"
    );
    let mut c = Config::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    c.device.initial_energy_j = c.device.fire_threshold_j;
    let mut sim = Simulation::new(c.clone()).unwrap();
    let mut renderer = Renderer::new(c.clone(), false);
    let ticks_per_frame = (1.0 / (c.simulation.step_s * f64::from(c.render.fps))).round() as u32;
    let mut worst = 0.0f64;
    let mut total = 0.0;
    let mut frames = 0;
    let mut tick = 0u64;
    let mut log = String::new();
    let wall = portal_core::physics::ballistics::Wall::from_config(&c);
    while sim.snapshot().time_s < 4.0 {
        let start = Instant::now();
        let mut core_ms = 0.0;
        for _ in 0..ticks_per_frame {
            let core = Instant::now();
            let events = sim.step(if tick == 0 { &[Command::Fire] } else { &[] });
            let snapshot = sim.snapshot();
            core_ms += core.elapsed().as_secs_f64() * 1000.0;
            renderer.observe(&snapshot, &events).unwrap();
            tick += 1;
        }
        let liquid_ms = start.elapsed().as_secs_f64() * 1000.0 - core_ms;
        let s = sim.snapshot();
        let overlay = Instant::now();
        renderer.gpu_overlay_with_player(&s, false, None);
        let overlay_ms = overlay.elapsed().as_secs_f64() * 1000.0;
        let n = renderer.liquid.fluid.particles.len();
        let pairs = renderer.liquid.fluid.stats.neighbor_pairs as f64 / n.max(1) as f64;
        let resting = renderer
            .liquid
            .fluid
            .particles
            .iter()
            .filter(|p| p.velocity.length() < 0.05)
            .count();
        let on_wall = renderer
            .liquid
            .fluid
            .particles
            .iter()
            .filter(|p| (p.position - wall.center).dot(wall.normal).abs() < 0.02)
            .count();
        if frames % 6 == 0 || std::env::var_os("PERF_ALL").is_some() {
            log += &format!(
                "t={:.2} {:<10} N={n:<4} nucleo={core_ms:6.2} ms liquido={liquid_ms:7.2} ms overlay={overlay_ms:6.2} ms vizinhos={pairs:.0} paradas={resting} parede={on_wall}\n",
                s.time_s,
                s.state.label()
            );
        }
        worst = worst.max(core_ms + liquid_ms + overlay_ms);
        total += core_ms + liquid_ms + overlay_ms;
        frames += 1;
    }
    println!(
        "{log}quadros={frames} medio={:.2} ms pior={worst:.2} ms",
        total / f64::from(frames)
    );
}
