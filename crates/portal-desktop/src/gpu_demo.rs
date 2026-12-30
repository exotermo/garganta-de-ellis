//! Repeatable offscreen exercise of the same render graph used by the window.
use crate::{Args, Result, gpu::Gpu};
use portal_core::{Command, Config, Simulation, liquid_settings::LiquidView};
use portal_render::Renderer;
use serde_json::json;

pub fn run(args: &Args, config: Config) -> Result<()> {
    if !args.at.is_finite() || !(0.0..=20.0).contains(&args.at) {
        return Err("at must be in [0,20] seconds".into());
    }
    if args.gpu_demo && args.gpu_render {
        return Err("choose gpu-demo or gpu-render".into());
    }
    let net_power =
        config.device.reactor_power_w * config.device.efficiency - config.device.auxiliary_power_w;
    let target = if config.network.enabled {
        portal_core::network::plan(&config, 0, config.device.initial_energy_j).required_charge_j
    } else {
        config.device.fire_threshold_j
    };
    let launch = ((target - config.device.initial_energy_j) / net_power).max(0.0);
    if args.gpu_demo && launch > 18. {
        return Err(
            "gpu-demo requires charge time <=18s; use gpu-render for an individual frame".into(),
        );
    }
    if args.gpu_demo {
        std::fs::create_dir_all(args.output.parent().unwrap_or(std::path::Path::new(".")))?;
        std::fs::create_dir(&args.output)?;
    }
    let mut renderer = Renderer::new(config.clone(), !args.no_optics);
    if args.fluid_view {
        renderer.set_view(LiquidView::Surface);
    }
    let mut gpu = pollster::block_on(Gpu::new(
        None,
        None,
        args.backend.bits(),
        args.fallback,
        config.render.width,
        config.render.height,
    ))?;
    gpu.enable_effects(&config, renderer.optics.as_ref())?;
    let mut sim = Simulation::new(config.clone())?;
    let h = config.simulation.step_s;
    let times = if args.gpu_demo {
        // Slow charge samples, high-rate 0.125s launch, then portal growth.
        let mut times = vec![
            0.,
            launch * 0.25,
            launch * 0.5,
            launch * 0.75,
            (launch - h).max(0.),
        ];
        times.extend((0..16).map(|i| launch + i as f64 / 120.));
        times.extend((1..25).map(|i| launch + 0.125 + i as f64 * 0.075));
        times.sort_by(f64::total_cmp);
        times.dedup_by(|a, b| (*a - *b).abs() < h * 0.1);
        times
    } else {
        vec![args.at]
    };
    let mut frames = vec![];
    let volume = if args.mute { 0.0 } else { args.volume };
    let mut track = args
        .audio_out
        .as_ref()
        .map(|_| crate::audio::Track::new(crate::audio::FILE_RATE, volume, true));
    let listener = crate::audio::Track::scene_listener(&config);
    for (index, time) in times.into_iter().enumerate() {
        let target = (time / h).round() as u64;
        while sim.snapshot().tick < target {
            let events = sim.step(if sim.snapshot().tick == 0 {
                &[Command::Fire]
            } else {
                &[]
            });
            let s = sim.snapshot();
            renderer.observe(&s, &events)?;
            if let Some(track) = &mut track {
                let splashed = renderer.liquid.fluid.stats.splashed;
                track.tick(&config, &s, &events, listener, None, splashed, false, h);
            }
        }
        let s = sim.snapshot();
        gpu.update_effects(&s, &renderer.liquid.fluid, renderer.view());
        let overlay = renderer.gpu_overlay(&s, false);
        let frame = gpu.offscreen(overlay)?;
        // Repeating a render with no physics advance must produce identical pixels.
        let repeat = gpu.offscreen(overlay)?;
        if frame.rgba != repeat.rgba {
            return Err("paused GPU render is not deterministic".into());
        }
        let output = if args.gpu_demo {
            args.output.join(format!("frame-{index:04}.png"))
        } else {
            args.output.clone()
        };
        frame.save_png(&output, &serde_json::to_string(&s)?)?;
        frames.push(json!({"index":index,"time_s":s.time_s,"state":s.state,"aperture":s.aperture,"charge":s.charge_fraction,"particles":renderer.liquid.fluid.particles.len(),"output":output,"repeat_matches":true}));
    }
    if let (Some(track), Some(path)) = (&track, &args.audio_out) {
        track.save(path)?;
    }
    let report = json!({"audio_out":args.audio_out,"version":env!("CARGO_PKG_VERSION"),"config":config,"commands":[{"tick":0,"command":{"type":"fire"}}],"adapter":gpu.report,"frames":frames,"physics_step_s":h,"width":config.render.width,"height":config.render.height,"window_tested":false,"appliance_tested":false,"particle_solver":"CPU PBF","surface_and_portal":"GPU WGSL","time_basis":"simulation time; repeated readback identical"});
    let report_path = if args.gpu_demo {
        args.output.join("report.json")
    } else {
        args.output.with_extension("json")
    };
    std::fs::write(report_path, serde_json::to_string_pretty(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
