//! Reproducible walk -> cross -> turn around -> return using the live app's APIs.
use crate::{Args, Result, gpu::Gpu};
use portal_core::{
    Command, Config, Simulation,
    player::{MovementInput, Player},
};
use portal_render::Renderer;
use serde_json::json;

pub fn run(args: &Args, config: Config) -> Result<()> {
    if !config.network.enabled {
        return Err(
            "walk-demo requires a paired network; use config/network/traversal.toml".into(),
        );
    }
    std::fs::create_dir_all(args.output.parent().unwrap_or(std::path::Path::new(".")))?;
    std::fs::create_dir(&args.output)?;
    let mut player = Player::new(&config)?;
    let mut sim = Simulation::new(config.clone())?;
    let mut renderer = Renderer::new(config.clone(), !args.no_optics);
    let mut gpu = pollster::block_on(Gpu::new(
        None,
        None,
        args.backend.bits(),
        args.fallback,
        config.render.width,
        config.render.height,
    ))?;
    gpu.enable_effects(&config, renderer.optics.as_ref())?;
    gpu.set_touch_controls(args.touch_controls);
    let h = config.simulation.step_s;
    let mut events = vec![];
    let mut trace = vec![];
    let mut frames = vec![];
    let mut turned = false;
    let volume = if args.mute { 0.0 } else { args.volume };
    let mut track = args
        .audio_out
        .as_ref()
        .map(|_| crate::audio::Track::new(crate::audio::FILE_RATE, volume, true));
    // More samples around the two crossings; each timestamp is recorded explicitly.
    let times = [
        0.0, 2.0, 3.8, 4.0, 5.0, 6.0, 7.0, 7.25, 7.5, 8.0, 8.5, 9.0, 9.5, 10.0, 10.5, 11.0, 11.5,
        12.5, 13.5,
    ];
    for (index, time) in times.into_iter().enumerate() {
        let target = (time / h).round() as u64;
        while sim.snapshot().tick < target {
            let before = sim.snapshot();
            if before.time_s >= 9.0 - h * 0.1 && !turned {
                player.look(std::f64::consts::PI, 0.0);
                turned = true;
            }
            let moving =
                (4.0..8.5).contains(&before.time_s) || (9.0..13.0).contains(&before.time_s);
            let input = MovementInput {
                forward: f64::from(moving),
                ..Default::default()
            };
            let device_events = sim.step(if before.tick == 0 {
                &[Command::Fire]
            } else {
                &[]
            });
            let snapshot = sim.snapshot();
            renderer.observe(&snapshot, &device_events)?;
            let crossed = player.step(&config, &snapshot, input, h)?;
            if let Some(track) = &mut track {
                let body = portal_render::audio::BodyMotion {
                    feet_m: player.feet_m,
                    velocity_m_s: player.velocity_m_s,
                    grounded: player.grounded,
                    height_m: player.height(&config),
                    traversals: crossed.len() as u32,
                };
                let listener = crate::audio::Track::listener(player.camera(&config));
                let splashed = renderer.liquid.fluid.stats.splashed;
                track.tick(
                    &config,
                    &snapshot,
                    &device_events,
                    listener,
                    Some(body),
                    splashed,
                    false,
                    h,
                );
            }
            events.extend(crossed);
            trace.push(json!({"tick":snapshot.tick,"input":input,"turn_yaw_rad":if turned && before.time_s < 9.0 + h * 0.1 { std::f64::consts::PI } else {0.0},"player":player}));
        }
        let s = sim.snapshot();
        renderer.set_touch_panel(
            args.touch_controls
                .then_some(portal_render::touch::PanelState::default()),
        );
        gpu.set_camera(Some(player.camera(&config)));
        gpu.update_effects(&s, &renderer.liquid.fluid, renderer.view());
        let overlay = renderer.gpu_overlay_with_player(&s, false, Some(&player));
        let frame = gpu.offscreen(overlay)?;
        if frame.rgba != gpu.offscreen(overlay)?.rgba {
            return Err("paused traversal frame differs".into());
        }
        let output = args.output.join(format!("frame-{index:04}.png"));
        frame.save_png(
            &output,
            &serde_json::to_string(&json!({"simulation":s,"player":player}))?,
        )?;
        frames.push(json!({"index":index,"time_s":s.time_s,"output":output,"player":player,"repeat_matches":true}));
    }
    let passed = events.len() == 2
        && !events[0].from_exit
        && events[1].from_exit
        && player.feet_m.z < config.world.wall_center_m.z
        && player.forward.z < -0.99;
    if let (Some(track), Some(path)) = (&track, &args.audio_out) {
        track.save(path)?;
    }
    let report = json!({"audio_out":args.audio_out,"version":env!("CARGO_PKG_VERSION"),"config":config,"touch_controls":args.touch_controls,"adapter":gpu.report,"passed":passed,
        "events":events,"frames":frames,"final_player":player,"final_device":sim.snapshot(),
        "script":"Fire at tick 0; forward 4..8.5 s; yaw PI at 9 s; forward 9..13 s; stop at 13.5 s",
        "window_tested":false,"appliance_tested":false});
    std::fs::write(
        args.output.join("movement.json"),
        serde_json::to_string(&trace)?,
    )?;
    std::fs::write(
        args.output.join("report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    if !passed {
        return Err(
            "script did not complete a round trip; inspect profile and movement trace".into(),
        );
    }
    Ok(())
}
