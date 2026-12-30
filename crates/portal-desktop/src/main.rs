mod audio;
mod controls;
mod effects;
mod gpu;
mod gpu_demo;
mod mouse_navigation;
mod spacetime_web;
mod walk_demo;
use clap::{Parser, ValueEnum};
use portal_core::{Command, Config, Simulation, clock::FixedClock, player::Player};
use portal_render::Renderer;
use std::{
    error::Error,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{
        DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent,
    },
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::KeyCode,
    window::{CursorGrabMode, Window, WindowId},
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Backend {
    Auto,
    Vulkan,
    Gl,
}
impl Backend {
    fn bits(self) -> wgpu::Backends {
        match self {
            Self::Auto => wgpu::Backends::VULKAN | wgpu::Backends::GL,
            Self::Vulkan => wgpu::Backends::VULKAN,
            Self::Gl => wgpu::Backends::GL,
        }
    }
}
#[derive(Parser)]
#[command(
    version,
    about = "Rust portal simulator; Vulkan/GLES fluid surface, portal and HDR effects"
)]
struct Args {
    /// Desktop mouse navigation: hold left to walk, right-drag to look, wheel to step.
    #[arg(long, conflicts_with_all = ["touch_controls", "cpu_renderer", "walk_demo", "gpu_render", "gpu_demo", "gpu_probe", "list_adapters"])]
    mouse_controls: bool,
    /// Large tap buttons for phones/RDP; enables walking without keyboard or cursor grab.
    #[arg(long, conflicts_with = "cpu_renderer")]
    touch_controls: bool,
    /// Enable the human capsule and first-person controls (GPU renderer required).
    #[arg(long, conflicts_with = "cpu_renderer")]
    walk: bool,
    /// Carry the device in the hand: it follows the camera, aims at the crosshair and
    /// shows its 300×300 screen (H toggles). Implies first-person walking.
    #[arg(long, conflicts_with = "cpu_renderer")]
    handheld: bool,
    /// Scripted round-trip traversal with GPU frames and movement trace; no window.
    #[arg(long, conflicts_with_all = ["cpu_renderer", "gpu_demo", "gpu_render", "gpu_probe", "list_adapters"])]
    walk_demo: bool,
    #[arg(long, default_value = "config/default.toml")]
    config: PathBuf,
    #[arg(long, value_enum, default_value = "auto")]
    backend: Backend,
    /// Explicitly request a fallback/software adapter, useful for headless diagnostics.
    #[arg(long)]
    fallback: bool,
    /// Enumerate adapters without creating a window.
    #[arg(long)]
    list_adapters: bool,
    /// Render offscreen and compare GPU pixels with CPU input; no window is created.
    #[arg(long)]
    gpu_probe: bool,
    /// Export an actual GPU frame without a window, after observing every physics tick.
    #[arg(long)]
    gpu_render: bool,
    /// Export a GPU sequence covering charge, discharge, impact and portal growth.
    #[arg(long)]
    gpu_demo: bool,
    #[arg(long, default_value_t = 3.8)]
    at: f64,
    #[arg(long, default_value = "output/previews/gpu-probe.png")]
    output: PathBuf,
    #[arg(long)]
    no_optics: bool,
    /// Use the CPU reference renderer and legacy GPU framebuffer presenter.
    #[arg(long, conflicts_with_all = ["gpu_render", "gpu_demo"])]
    cpu_renderer: bool,
    /// Start in the enlarged liquid scene; F cycles scene/particles/HUD.
    #[arg(long)]
    fluid_view: bool,
    #[arg(long, default_value_t = 1.0)]
    time_scale: f64,
    /// Write the synthesized sound of a headless run (gpu-demo, walk-demo) to a WAV file.
    #[arg(long, value_name = "WAV")]
    audio_out: Option<PathBuf>,
    /// No sound.
    #[arg(long)]
    mute: bool,
    /// Master volume in [0, 1].
    #[arg(long, default_value_t = 0.8)]
    volume: f64,
    /// Serve a live web page of the spacetime fabric (weak field and Ellis throat) while
    /// the window runs. Default address 127.0.0.1:8787; use 0.0.0.0:PORT only on a trusted
    /// network (for a phone on the same Wi-Fi).
    #[arg(long, value_name = "ADDR", num_args = 0..=1, default_missing_value = "127.0.0.1:8787")]
    spacetime_web: Option<String>,
}
fn main() {
    if let Err(error) = run() {
        eprintln!("portal-desktop: {error}");
        std::process::exit(1);
    }
}
fn run() -> Result<()> {
    let args = Args::parse();
    if !args.time_scale.is_finite() || !(0.05..=10.0).contains(&args.time_scale) {
        return Err("time-scale must be in [0.05,10]".into());
    }
    if !args.volume.is_finite() || !(0.0..=1.0).contains(&args.volume) {
        return Err("volume must be in [0,1]".into());
    }
    if args.list_adapters {
        let instance = gpu::instance(args.backend.bits(), None);
        let adapters = pollster::block_on(instance.enumerate_adapters(args.backend.bits()));
        println!(
            "{}",
            serde_json::to_string_pretty(
                &adapters.iter().map(gpu::adapter_report).collect::<Vec<_>>()
            )?
        );
        if adapters.is_empty() {
            return Err("no adapters found; inspect drivers or use the CPU CLI".into());
        }
        return Ok(());
    }
    let mut c = Config::from_toml(&std::fs::read_to_string(&args.config)?)?;
    if args.handheld {
        c.handheld.enabled = true;
    }
    if c.handheld.enabled && !(args.walk_demo || args.gpu_render || args.gpu_demo) {
        c.player.enabled = true;
    }
    if args.walk || args.walk_demo || args.touch_controls || args.mouse_controls {
        c.player.enabled = true;
    }
    if c.player.enabled && args.cpu_renderer {
        return Err("first-person traversal requires the GPU renderer".into());
    }
    if args.walk_demo {
        return walk_demo::run(&args, c);
    }
    if args.gpu_render || args.gpu_demo {
        return gpu_demo::run(&args, c);
    }
    if args.gpu_probe {
        let gpu = pollster::block_on(gpu::Gpu::new(
            None,
            None,
            args.backend.bits(),
            args.fallback,
            c.render.width,
            c.render.height,
        ))?;
        let mut sim = Simulation::new(c.clone())?;
        let count = (5.0 / c.simulation.step_s).ceil() as u64;
        for tick in 0..count {
            sim.step(if tick == 0 { &[Command::Fire] } else { &[] });
        }
        let mut renderer = Renderer::new(c, !args.no_optics);
        let frame = renderer.render(&sim.snapshot(), false);
        let output = gpu.offscreen(frame)?;
        let max_delta = frame
            .rgba
            .iter()
            .zip(&output.rgba)
            .map(|(&a, &b)| a.abs_diff(b))
            .max()
            .unwrap_or(0);
        output.save_png(
            &args.output,
            "Offscreen wgpu diagnostic; not Atom/display qualification",
        )?;
        let report = serde_json::json!({"adapter":gpu.report,"offscreen_matches":max_delta<=1,"max_channel_delta":max_delta,"width":frame.width,"height":frame.height,"output":args.output,"window_tested":false,"atom_tested":false});
        let report_path = args.output.with_extension("json");
        std::fs::write(report_path, serde_json::to_string_pretty(&report)?)?;
        println!("{}", serde_json::to_string_pretty(&report)?);
        if max_delta > 1 {
            return Err("GPU output differs from source framebuffer".into());
        }
        return Ok(());
    }
    let sim = Simulation::new(c.clone())?;
    let clock = FixedClock::new(c.simulation.step_s, 64)?;
    let renderer = Renderer::new(c.clone(), !args.no_optics);
    let player = c.player.enabled.then(|| Player::new(&c)).transpose()?;
    let spacetime = args
        .spacetime_web
        .as_deref()
        .map(spacetime_web::SpacetimeWeb::start)
        .transpose()
        .map_err(|e| format!("spacetime web page: {e}"))?;
    if let Some(web) = &spacetime {
        println!("Tecido do espaço-tempo: http://{}/", web.address);
    }
    let sound = if args.mute {
        None
    } else {
        match audio::Speaker::open(args.volume) {
            Ok(speaker) => {
                println!("Som: {}", speaker.description);
                Some(speaker)
            }
            Err(e) => {
                eprintln!("portal-desktop: sem som ({e}); seguindo em silêncio");
                None
            }
        }
    };
    let mut app = App {
        sound,
        focused: true,
        mouse_controls: args.mouse_controls,
        mouse_navigation: mouse_navigation::MouseNavigation::default(),
        touch_controls: args.touch_controls,
        cursor_position: None,
        tap_filter: controls::TapFilter::default(),
        player,
        controls: controls::Controls::default(),
        cursor_captured: false,
        config: c,
        sim,
        clock,
        renderer,
        window: None,
        gpu: None,
        backend: args.backend,
        fallback: args.fallback,
        paused: false,
        minimized: false,
        commands: Vec::new(),
        last_update: Instant::now(),
        next_draw: Instant::now(),
        time_scale: args.time_scale,
        error: None,
        cpu_renderer: args.cpu_renderer,
        inspect_device: false,
        spacetime,
        next_spacetime: Instant::now(),
    };
    if args.fluid_view {
        app.renderer
            .set_view(portal_core::liquid_settings::LiquidView::Surface);
    }
    EventLoop::new()?.run_app(&mut app)?;
    if let Some(error) = app.error {
        return Err(error.into());
    }
    Ok(())
}
struct App {
    /// Live sound; None when muted or without an output device (e.g. RDP).
    sound: Option<audio::Speaker>,
    focused: bool,
    mouse_controls: bool,
    mouse_navigation: mouse_navigation::MouseNavigation,
    touch_controls: bool,
    cursor_position: Option<(f64, f64)>,
    tap_filter: controls::TapFilter,
    player: Option<Player>,
    controls: controls::Controls,
    cursor_captured: bool,
    config: Config,
    sim: Simulation,
    clock: FixedClock,
    renderer: Renderer,
    window: Option<Arc<Window>>,
    gpu: Option<gpu::Gpu>,
    backend: Backend,
    fallback: bool,
    paused: bool,
    minimized: bool,
    commands: Vec<Command>,
    last_update: Instant,
    next_draw: Instant,
    time_scale: f64,
    error: Option<String>,
    cpu_renderer: bool,
    /// Visual-only orbit camera that shows the whole device model; the simulation still aims
    /// from the player's eyes.
    inspect_device: bool,
    spacetime: Option<spacetime_web::SpacetimeWeb>,
    next_spacetime: Instant,
}
impl App {
    /// Sound for one tick, heard from the view camera (or the configured scene camera).
    fn play_tick(&mut self, events: &[portal_core::domain::DomainEvent], traversals: u32, dt: f64) {
        if self.sound.is_none() {
            return;
        }
        let s = self.sim.snapshot();
        let listener = self.view_camera(&s).map_or(
            audio::Track::scene_listener(&self.config),
            audio::Track::listener,
        );
        let body = self
            .player
            .as_ref()
            .map(|p| portal_render::audio::BodyMotion {
                feet_m: p.feet_m,
                velocity_m_s: p.velocity_m_s,
                grounded: p.grounded,
                height_m: p.height(&self.config),
                traversals,
            });
        let splashed = self.renderer.liquid.fluid.stats.splashed;
        let ducked = self.paused || !self.focused;
        if let Some(sound) = &mut self.sound {
            sound.tick(
                &self.config,
                &s,
                events,
                listener,
                body,
                splashed,
                ducked,
                dt,
            );
        }
    }
    fn view_camera(&self, s: &portal_core::Snapshot) -> Option<portal_core::player::ViewPose> {
        if self.inspect_device {
            return Some(effects::inspection_camera(s));
        }
        self.player.as_ref().map(|p| p.camera(&self.config))
    }
    fn navigation_point(&self, position: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let size = self.window.as_ref()?.inner_size();
        let (x, y) = portal_render::touch::source_point(
            (self.config.render.width, self.config.render.height),
            (size.width, size.height),
            position?,
        )?;
        Some((
            x / f64::from(self.config.render.width),
            y / f64::from(self.config.render.height),
        ))
    }
    fn mouse_button(&mut self, button: MouseButton, state: ElementState) {
        if self.paused {
            return;
        }
        let point = self.navigation_point(self.cursor_position);
        if self.mouse_navigation.button(button, state, point) && self.commands.len() < 128 {
            self.commands.push(Command::Fire);
        }
        if button == MouseButton::Left
            && state == ElementState::Released
            && let Some(player) = &mut self.player
        {
            player.velocity_m_s.x = 0.0;
            player.velocity_m_s.z = 0.0;
        }
    }
    fn pointer_tap(&mut self, position: (f64, f64), touch: bool) {
        if self.tap_filter.accept(Instant::now(), touch, position) {
            self.panel_click(position);
        }
    }
    fn stop_movement(&mut self) {
        self.controls.clear();
        self.mouse_navigation.clear();
        if let Some(player) = &mut self.player {
            player.velocity_m_s.x = 0.0;
            player.velocity_m_s.z = 0.0;
        }
    }
    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.stop_movement();
        self.last_update = Instant::now();
        self.clock.reset();
    }
    fn panel_click(&mut self, position: (f64, f64)) {
        use portal_render::touch::{self, Action};
        let Some(window) = &self.window else {
            return;
        };
        let size = window.inner_size();
        let Some((x, y)) = touch::source_point(
            (self.config.render.width, self.config.render.height),
            (size.width, size.height),
            position,
        ) else {
            return;
        };
        let Some(action) = touch::hit(self.config.render.width, self.config.render.height, x, y)
        else {
            return;
        };
        if action == Action::Pause {
            self.toggle_pause();
            return;
        }
        if action == Action::Stop {
            self.stop_movement();
            return;
        }
        if self.paused {
            return;
        }
        if action.is_motion() {
            self.controls.tap(action);
            if self.controls.panel_state(false).motion.is_none() {
                self.stop_movement();
            }
            return;
        }
        let turn = 15.0_f64.to_radians();
        match action {
            Action::TurnLeft | Action::TurnRight | Action::LookUp | Action::LookDown => {
                if let Some(player) = &mut self.player {
                    let (yaw, pitch) = match action {
                        Action::TurnLeft => (-turn, 0.0),
                        Action::TurnRight => (turn, 0.0),
                        Action::LookUp => (0.0, turn),
                        _ => (0.0, -turn),
                    };
                    player.look(yaw, pitch);
                }
            }
            Action::Fire | Action::Close | Action::Destination if self.commands.len() < 128 => {
                self.commands.push(match action {
                    Action::Fire => Command::Fire,
                    Action::Close => Command::Cancel,
                    _ => Command::SelectDestination {
                        index: (self.sim.snapshot().destination + 1)
                            % self.config.portal.destinations.len(),
                    },
                });
            }
            _ => self.controls.tap(action),
        }
    }
    fn capture_cursor(&mut self, capture: bool) {
        if let Some(window) = &self.window {
            if capture {
                let result = window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
                if let Err(error) = result {
                    eprintln!("Mouse capture unavailable: {error}; use arrow keys");
                    return;
                }
            } else {
                let _ = window.set_cursor_grab(CursorGrabMode::None);
            }
            window.set_cursor_visible(!capture);
            self.cursor_captured = capture;
        }
    }
    fn fail(&mut self, event_loop: &ActiveEventLoop, error: impl std::fmt::Display) {
        self.error = Some(error.to_string());
        event_loop.exit();
    }
    fn draw(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        if self.minimized {
            return Ok(());
        }
        let start = Instant::now();
        let elapsed = start.duration_since(self.last_update).as_secs_f64();
        self.last_update = start;
        // The device follows the eyes; the newest pose replaces any not yet consumed.
        if self.config.handheld.enabled
            && !self.paused
            && let Some(player) = &self.player
        {
            let eye = player.camera(&self.config);
            if let Some(pose) =
                portal_core::handheld::grip_pose(&self.config, eye.position_m, eye.forward, eye.up)
                && pose != self.sim.snapshot().device
            {
                self.commands.retain(|c| !matches!(c, Command::Aim { .. }));
                if self.commands.len() < 128 {
                    self.commands.push(Command::Aim {
                        emitter_m: pose.emitter_m,
                        sight: pose.sight,
                    });
                }
            }
        }
        let batch = self.clock.accumulate(if self.paused {
            0.0
        } else {
            elapsed * self.time_scale
        })?;
        let mut traversals = 0u32;
        if self.paused {
            // Paused: keep the ambience going, lowered.
            self.play_tick(&[], 0, elapsed.min(0.1));
        } else {
            for tick in 0..batch.ticks {
                let events = self.sim.step(if tick == 0 { &self.commands } else { &[] });
                self.renderer.observe(&self.sim.snapshot(), &events)?;
                if let Some(player) = &mut self.player {
                    let (yaw, pitch) = self.controls.look();
                    player.look(
                        yaw * self.config.simulation.step_s * 1.8,
                        pitch * self.config.simulation.step_s * 1.8,
                    );
                    let mut input = self.controls.take();
                    if self.mouse_controls {
                        input.forward = (input.forward
                            + self
                                .mouse_navigation
                                .take(self.config.simulation.step_s)
                                .forward)
                            .clamp(-1.0, 1.0);
                    }
                    let crossed = player.step(
                        &self.config,
                        &self.sim.snapshot(),
                        input,
                        self.config.simulation.step_s,
                    )?;
                    traversals += crossed.len() as u32;
                    for event in crossed {
                        println!(
                            "{}",
                            serde_json::json!({"type":"human_traversal", "event":event})
                        );
                    }
                }
                self.play_tick(&events, traversals, self.config.simulation.step_s);
                traversals = 0;
                if tick == 0 {
                    self.commands.clear();
                }
                for event in events {
                    println!("{}", serde_json::to_string(&event)?);
                }
            }
        }
        let snapshot = self.sim.snapshot();
        self.renderer.set_mouse_navigation(self.mouse_controls);
        self.renderer.set_touch_panel(
            self.touch_controls
                .then(|| self.controls.panel_state(self.paused)),
        );
        // The web page follows at 10 Hz; the base config keeps its map fixed.
        if let Some(web) = &self.spacetime
            && start >= self.next_spacetime
        {
            let view = portal_core::spacetime::view(&self.config, &snapshot, self.player.as_ref());
            web.publish(serde_json::to_string(&view)?);
            self.next_spacetime = start + Duration::from_millis(100);
        }
        let camera = self.view_camera(&snapshot);
        if let (Some(gpu), Some(window)) = (&mut self.gpu, &self.window) {
            gpu.set_touch_controls(self.touch_controls);
            gpu.set_camera(camera);
            if self.config.handheld.enabled {
                gpu.update_device_screen(&self.renderer.device_frame(&snapshot));
            }
            gpu.update_effects(&snapshot, &self.renderer.liquid.fluid, self.renderer.view());
            let frame = if self.cpu_renderer {
                self.renderer.render(&snapshot, self.paused)
            } else {
                self.renderer
                    .gpu_overlay_with_player(&snapshot, self.paused, self.player.as_ref())
            };
            gpu.present(frame, window)?;
            window.set_title(&format!(
                "portal-sim | {} | {:.2}x | CPU {:.1} ms | backlog {:.3} s",
                snapshot.state.label(),
                self.time_scale,
                start.elapsed().as_secs_f64() * 1000.0,
                batch.backlog_s
            ));
        }
        self.next_draw = start + Duration::from_secs_f64(1.0 / f64::from(self.config.render.fps));
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_draw));
        Ok(())
    }
}
impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.last_update = Instant::now();
        self.minimized = false;
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("portal-sim")
            .with_maximized(self.touch_controls)
            .with_inner_size(if self.touch_controls {
                winit::dpi::LogicalSize::new(
                    f64::from(self.config.render.width),
                    f64::from(self.config.render.height),
                )
            } else {
                winit::dpi::LogicalSize::new(960.0, 720.0)
            })
            .with_min_inner_size(winit::dpi::LogicalSize::new(320.0, 240.0));
        let window = match event_loop.create_window(attributes) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.fail(event_loop, e);
                return;
            }
        };
        match pollster::block_on(gpu::Gpu::new(
            Some(window.clone()),
            Some(event_loop.owned_display_handle()),
            self.backend.bits(),
            self.fallback,
            self.config.render.width,
            self.config.render.height,
        )) {
            Ok(mut gpu) => {
                if !self.cpu_renderer
                    && let Err(error) =
                        gpu.enable_effects(&self.config, self.renderer.optics.as_ref())
                {
                    self.fail(event_loop, error);
                    return;
                }
                println!("{}", serde_json::to_string_pretty(&gpu.report).unwrap());
                self.gpu = Some(gpu);
                self.window = Some(window);
                self.last_update = Instant::now();
            }
            Err(error) => self.fail(event_loop, error),
        }
    }
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.stop_movement();
        self.capture_cursor(false);
        self.minimized = true;
        self.clock.reset();
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor_position = Some((position.x, position.y));
                if self.mouse_controls && !self.paused {
                    let point = self.navigation_point(self.cursor_position);
                    if point.is_none() {
                        self.stop_movement();
                    } else {
                        let (yaw, pitch) = self.mouse_navigation.moved(point);
                        if let Some(player) = &mut self.player {
                            player.look(yaw, pitch);
                        }
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.cursor_position = None;
                if self.mouse_controls {
                    self.stop_movement();
                }
            }
            WindowEvent::MouseWheel { delta, .. } if self.mouse_controls && !self.paused => {
                if self.navigation_point(self.cursor_position).is_some() {
                    let lines = match delta {
                        MouseScrollDelta::LineDelta(_, y) => f64::from(y),
                        MouseScrollDelta::PixelDelta(p) => p.y / 100.0,
                    };
                    self.mouse_navigation.scroll(lines);
                }
            }
            WindowEvent::Touch(touch) if self.touch_controls => {
                if touch.phase == TouchPhase::Started {
                    self.pointer_tap((touch.location.x, touch.location.y), true);
                } else if touch.phase == TouchPhase::Cancelled {
                    self.stop_movement();
                }
            }
            WindowEvent::Focused(true) => self.focused = true,
            WindowEvent::Focused(false) => {
                self.focused = false;
                self.stop_movement();
                self.cursor_position = None;
                self.capture_cursor(false);
            }
            WindowEvent::MouseInput { state, button, .. } if self.player.is_some() => {
                if self.mouse_controls {
                    self.mouse_button(button, state);
                    return;
                }
                if state != ElementState::Pressed {
                    return;
                }
                if self.touch_controls {
                    // RDP normally sends absolute cursor events and mouse clicks.
                    // Ignore a synthetic mouse click immediately following native touch.
                    if button == MouseButton::Left
                        && let Some(position) = self.cursor_position
                    {
                        self.pointer_tap(position, false);
                    }
                    return;
                }
                if button == MouseButton::Right {
                    self.capture_cursor(!self.cursor_captured);
                }
                if button == MouseButton::Left && self.commands.len() < 128 {
                    self.commands.push(Command::Fire);
                }
            }
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.cursor_position = None;
                if self.mouse_controls {
                    self.stop_movement();
                }
                self.minimized = size.width == 0 || size.height == 0;
                self.last_update = Instant::now();
                if self.minimized {
                    self.stop_movement();
                    self.clock.reset();
                } else {
                    if let Some(gpu) = &mut self.gpu {
                        gpu.resize(size.width, size.height);
                    }
                    self.next_draw = Instant::now();
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let Some(code) = controls::key_code(event.physical_key, &event.logical_key) {
                    if self.player.is_some()
                        && self.controls.keyboard(code, event.state, event.repeat)
                    {
                        return;
                    }
                    if event.state != ElementState::Pressed || event.repeat {
                        return;
                    }
                    match code {
                        KeyCode::Escape => {
                            if self.mouse_controls {
                                self.stop_movement();
                            } else if self.cursor_captured {
                                self.capture_cursor(false);
                            } else {
                                event_loop.exit();
                            }
                        }
                        KeyCode::Space | KeyCode::Enter => {
                            if self.commands.len() < 128 {
                                self.commands.push(Command::Fire);
                            }
                        }
                        KeyCode::KeyC => {
                            if self.commands.len() < 128 {
                                self.commands.push(Command::Cancel);
                            }
                        }
                        KeyCode::Tab => {
                            let index = (self.sim.snapshot().destination + 1)
                                % self.config.portal.destinations.len();
                            if self.commands.len() < 128 {
                                self.commands.push(Command::SelectDestination { index });
                            }
                        }
                        KeyCode::KeyP => {
                            self.toggle_pause();
                        }
                        KeyCode::KeyR => match Simulation::new(self.config.clone()) {
                            Ok(sim) => {
                                self.sim = sim;
                                self.player = self.config.player.enabled.then(|| {
                                    Player::new(&self.config).expect("validated initial spawn")
                                });
                                self.stop_movement();
                                self.renderer.reset_effects();
                                self.commands.clear();
                                self.clock.reset();
                                self.last_update = Instant::now();
                            }
                            Err(e) => self.fail(event_loop, e),
                        },
                        KeyCode::KeyF => self.renderer.cycle_view(),
                        KeyCode::KeyH => {
                            let visible = !self.renderer.device_display();
                            self.renderer.set_device_display(visible);
                        }
                        KeyCode::KeyI => self.inspect_device = !self.inspect_device,
                        KeyCode::Minus => {
                            self.time_scale = if self.time_scale == 0.1 { 1.0 } else { 0.1 };
                        }
                        KeyCode::Equal => {
                            self.time_scale = if self.time_scale == 1.0 { 10.0 } else { 1.0 };
                        }
                        KeyCode::KeyS | KeyCode::F12 => {
                            let snapshot = self.sim.snapshot();
                            let stamp = std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_nanos();
                            let path = PathBuf::from(format!(
                                "output/previews/screenshot-{}-{stamp}.png",
                                snapshot.tick
                            ));
                            let camera = self.view_camera(&snapshot);
                            let result = (|| -> Result<()> {
                                let gpu = self.gpu.as_mut().ok_or("GPU not initialized")?;
                                gpu.set_touch_controls(self.touch_controls);
                                self.renderer.set_touch_panel(
                                    self.touch_controls
                                        .then(|| self.controls.panel_state(self.paused)),
                                );
                                gpu.set_camera(camera);
                                gpu.update_effects(
                                    &snapshot,
                                    &self.renderer.liquid.fluid,
                                    self.renderer.view(),
                                );
                                let overlay = if self.cpu_renderer {
                                    self.renderer.render(&snapshot, self.paused)
                                } else {
                                    self.renderer.gpu_overlay_with_player(
                                        &snapshot,
                                        self.paused,
                                        self.player.as_ref(),
                                    )
                                };
                                gpu.offscreen(overlay)?
                                    .save_png(&path, &serde_json::to_string(&snapshot)?)?;
                                Ok(())
                            })();
                            match result {
                                Ok(()) => println!("Screenshot: {}", path.display()),
                                Err(e) => eprintln!("Screenshot failed: {e}"),
                            }
                        }
                        _ => {}
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.draw(event_loop) {
                    self.fail(event_loop, error);
                }
            }
            _ => {}
        }
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if self.cursor_captured
            && !self.paused
            && let DeviceEvent::MouseMotion { delta } = event
            && let Some(player) = &mut self.player
        {
            let sensitivity = self.config.player.mouse_sensitivity_rad;
            player.look(delta.0 * sensitivity, -delta.1 * sensitivity);
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.minimized {
            event_loop.set_control_flow(ControlFlow::Wait);
            return;
        }
        if Instant::now() >= self.next_draw
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_draw));
    }
}
