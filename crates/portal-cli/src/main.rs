mod calibration;
mod fluid_demo;
use clap::{Parser, Subcommand};
use portal_core::{Command, Config, DomainEvent, Simulation, Snapshot, State};
use portal_render::Renderer;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    time::Instant,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const MAX_TICKS: u64 = 10_000_000;
#[derive(Parser)]
#[command(
    name = "portal-sim",
    version,
    about = "Rust portal-device simulator: physical models, fictitious device, independent HUD"
)]
struct Args {
    #[arg(long, global = true, default_value = "config/default.toml")]
    config: PathBuf,
    #[command(subcommand)]
    command: Action,
}
#[derive(Subcommand)]
enum Action {
    /// Validate configuration and report physical assumptions without initializing optics.
    Check,
    /// Inspect paired-mouth navigation and the fictional energy budget; no firing or consumption.
    Plan {
        #[arg(long, default_value_t = 0)]
        destination: usize,
    },
    /// Render a deterministic particle-fluid test tank, independent of device calibration.
    FluidDemo(fluid_demo::DemoArgs),
    /// Inspect atmosphere, nearest solid, predicted impact and configured firing constraints.
    Conditions {
        #[arg(long, default_value_t = 0.0)]
        at: f64,
    },
    /// Fit a candidate configuration from observed free-flight shots; hold out whole shots.
    Calibrate(calibration::CalibrateArgs),
    /// Generate explicitly synthetic observations and exercise the calibration workflow.
    CalibrationDemo {
        #[arg(long, default_value = "output/calibration/demo")]
        output: PathBuf,
    },
    /// Run fixed ticks, recording CSV, events, replay manifest and PNG previews.
    Simulate {
        #[arg(long, default_value_t = 70.0)]
        seconds: f64,
        #[arg(long)]
        scenario: Option<PathBuf>,
        #[arg(long, default_value = "output/runs/demo")]
        output: PathBuf,
        /// Export every N physics ticks, in addition to selected state previews; 0 disables sequences.
        #[arg(long, default_value_t = 0)]
        frame_every: u64,
        #[arg(long)]
        no_optics: bool,
    },
    /// Re-execute a saved run using its complete embedded config and command schedule.
    Replay { manifest: PathBuf },
    /// Render a single HUD at simulated time; a trigger is issued at tick zero.
    Render {
        #[arg(long, default_value_t = 5.0)]
        at: f64,
        #[arg(long, default_value = "output/previews/portal.png")]
        output: PathBuf,
        #[arg(long)]
        no_optics: bool,
    },
    /// Predict wall impact and first-order sensitivity to assumed speed/pitch/yaw uncertainty.
    Predict {
        #[arg(long, default_value_t = 0.0)]
        launch_time_s: f64,
        #[arg(long, default_value_t = 1.0)]
        speed_sigma: f64,
        #[arg(long, default_value_t = 0.5)]
        angle_sigma_degrees: f64,
    },
    /// Handheld fire control: rangefinder zones, elevation/azimuth correction, launch
    /// energy, navigation and live firing checks for one device pose; no consumption.
    Aim {
        /// Muzzle position "x,y,z" in metres; defaults to world.emitter_m.
        #[arg(long, value_parser = parse_vec3, allow_hyphen_values = true)]
        from: Option<portal_core::math::Vec3>,
        /// Sighted point "x,y,z"; the sight line runs from the muzzle to it.
        #[arg(long, value_parser = parse_vec3, conflicts_with = "sight", allow_hyphen_values = true)]
        to: Option<portal_core::math::Vec3>,
        /// Sight direction "x,y,z"; defaults to world.aim.
        #[arg(long, value_parser = parse_vec3, allow_hyphen_values = true)]
        sight: Option<portal_core::math::Vec3>,
        #[arg(long, default_value_t = 0)]
        destination: usize,
        /// Also save the handheld screen as PNG (handheld.display_px square).
        #[arg(long)]
        display: Option<PathBuf>,
    },
    /// Spacetime fabric at a simulated time (trigger at tick zero): weak field of the real
    /// masses and the Ellis throat of an open mouth. Prints JSON; --html saves the web page
    /// with this state embedded (the desktop serves it live with --spacetime-web).
    Spacetime {
        #[arg(long, default_value_t = 0.0)]
        at: f64,
        #[arg(long)]
        html: Option<PathBuf>,
    },
    /// Measure core tick cost on this machine; this does not benchmark a GPU or the Atom.
    Benchmark {
        #[arg(long, default_value_t = 100000)]
        ticks: u64,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScheduledCommand {
    tick: u64,
    command: Command,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    schema_version: u32,
    commands: Vec<ScheduledCommand>,
}
impl Default for Scenario {
    fn default() -> Self {
        Self {
            schema_version: 1,
            commands: vec![ScheduledCommand {
                tick: 0,
                command: Command::Fire,
            }],
        }
    }
}
impl Scenario {
    fn validate(&self, ticks: u64) -> Result<()> {
        if self.schema_version != 1 || self.commands.len() > 10000 {
            return Err("invalid scenario version or command count".into());
        }
        if self.commands.windows(2).any(|w| w[0].tick > w[1].tick) {
            return Err("scenario commands must be ordered by tick".into());
        }
        if self.commands.iter().any(|c| c.tick >= ticks) {
            return Err("scenario command occurs outside the requested run".into());
        }
        Ok(())
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema_version: u32,
    engine_version: String,
    profile: String,
    architecture: String,
    config: Config,
    config_toml: String,
    ticks: u64,
    scenario: Scenario,
    expected_final: serde_json::Value,
    expected_events: Vec<DomainEvent>,
}
fn parse_vec3(text: &str) -> std::result::Result<portal_core::math::Vec3, String> {
    let v: Vec<f64> = text
        .split(',')
        .map(|p| p.trim().parse::<f64>().map_err(|e| e.to_string()))
        .collect::<std::result::Result<_, _>>()?;
    match v[..] {
        [x, y, z] if v.iter().all(|c| c.is_finite()) => Ok(portal_core::math::Vec3::new(x, y, z)),
        _ => Err("expected three finite numbers: x,y,z".into()),
    }
}
fn main() {
    if let Err(error) = run() {
        eprintln!("portal-sim: {error}");
        std::process::exit(1);
    }
}
fn ticks_for(seconds: f64, c: &Config) -> Result<u64> {
    if !seconds.is_finite() || seconds < 0.0 {
        return Err("seconds must be finite and nonnegative".into());
    }
    let n = (seconds / c.simulation.step_s + 1e-9).floor();
    if n > MAX_TICKS as f64 {
        return Err(format!("run exceeds {MAX_TICKS} physics ticks").into());
    }
    Ok(n as u64)
}
fn fresh_file(path: &Path) -> Result<BufWriter<File>> {
    Ok(BufWriter::new(
        OpenOptions::new().write(true).create_new(true).open(path)?,
    ))
}
fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut out = fresh_file(path)?;
    serde_json::to_writer_pretty(&mut out, value)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}
fn execute(
    c: Config,
    ticks: u64,
    scenario: &Scenario,
    mut observe: impl FnMut(&Snapshot, &[DomainEvent]) -> Result<()>,
) -> Result<(Snapshot, Vec<DomainEvent>)> {
    if ticks > MAX_TICKS {
        return Err("too many ticks".into());
    }
    scenario.validate(ticks)?;
    let mut sim = Simulation::new(c)?;
    let mut cursor = 0;
    let mut all_events = Vec::new();
    observe(&sim.snapshot(), &[])?;
    for tick in 0..ticks {
        let mut commands = Vec::new();
        while cursor < scenario.commands.len() && scenario.commands[cursor].tick == tick {
            commands.push(scenario.commands[cursor].command);
            cursor += 1;
        }
        let events = sim.step(&commands);
        if all_events.len() + events.len() > 100000 {
            return Err("event budget exceeded (100000)".into());
        }
        observe(&sim.snapshot(), &events)?;
        all_events.extend(events);
    }
    Ok((sim.snapshot(), all_events))
}
fn csv_row(out: &mut impl Write, s: &Snapshot) -> Result<()> {
    write!(
        out,
        "{},{:.9},{},{:.6},{:.6},",
        s.tick,
        s.time_s,
        s.state.label(),
        s.energy_j,
        s.fluid_ml
    )?;
    if let Some(b) = s.projectile {
        write!(
            out,
            "{:.9},{:.9},{:.9},{:.9},{:.9},{:.9}",
            b.position.x, b.position.y, b.position.z, b.velocity.x, b.velocity.y, b.velocity.z
        )?;
    } else {
        write!(out, ",,,,,")?;
    }
    let e = &s.environment;
    write!(
        out,
        ",{:.9},{:.6},{:.6},{:.9},{:.9},{:.9},{:.9},{:.9},",
        s.flight_s,
        e.temperature_c,
        e.pressure_pa,
        e.relative_humidity,
        e.air_density_kg_m3,
        e.wind_m_s.x,
        e.wind_m_s.y,
        e.wind_m_s.z
    )?;
    if let Some(hit) = &s.first_solid {
        write!(out, "{:.9}", hit.distance_m)?;
    }
    writeln!(out)?;
    Ok(())
}
fn run() -> Result<()> {
    let args = Args::parse();
    if let Action::Replay { manifest } = args.command {
        return replay(&manifest);
    }
    let text = fs::read_to_string(&args.config)?;
    let c = Config::from_toml(&text)?;
    match args.command {
        Action::Plan { destination } => {
            if !c.network.enabled {
                return Err("plan requires network.enabled=true".into());
            }
            if destination >= c.network.destinations.len() {
                return Err("destination index out of range".into());
            }
            let plan = portal_core::network::plan(&c, destination, c.device.initial_energy_j);
            let assessment = portal_core::firing::assess(&c, 0.0)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"permitted":plan.permitted && assessment.permitted,"navigation_and_energy":plan,"environment_and_target":assessment})
                )?
            );
        }
        Action::FluidDemo(args) => fluid_demo::run(c, &args)?,
        Action::Conditions { at } => println!(
            "{}",
            serde_json::to_string_pretty(&portal_core::firing::assess(&c, at)?)?
        ),
        Action::Calibrate(args) => calibration::run(&c, &args)?,
        Action::CalibrationDemo { output } => calibration::demo(&c, &output)?,
        Action::Check => {
            let model = portal_core::physics::ballistics::Ballistics::from_config(&c);
            let target = if c.network.enabled {
                portal_core::network::plan(&c, 0, c.device.initial_energy_j).required_charge_j
            } else {
                c.device.fire_threshold_j
            };
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"valid":true,"schema_version":c.schema_version,"step_s":c.simulation.step_s,"mass_kg":model.mass_kg,"frontal_area_m2":model.area_m2,"ideal_charge_seconds":(target-c.device.initial_energy_j).max(0.0)/(c.device.reactor_power_w*c.device.efficiency-c.device.auxiliary_power_w),"dimensional_energy_scale_j":portal_core::physics::energy_scale_j(c.render.throat_radius_m),"environment":portal_core::environment::snapshot(&c,0.0),"model":"effective sphere; uncalibrated fluid; hypothetical static Ellis optics; fictitious reactor","config":c})
                )?
            );
        }
        Action::Simulate {
            seconds,
            scenario,
            output,
            frame_every,
            no_optics,
        } => {
            let ticks = ticks_for(seconds, &c)?;
            let scenario: Scenario = if let Some(path) = scenario {
                serde_json::from_str(&fs::read_to_string(path)?)?
            } else {
                Scenario::default()
            };
            scenario.validate(ticks)?;
            fs::create_dir_all(&output)?;
            // Claim the manifest path first, so a previous run cannot be silently replaced.
            let mut manifest_file = fresh_file(&output.join("run.json"))?;
            let mut csv = fresh_file(&output.join("trajectory.csv"))?;
            let mut event_file = fresh_file(&output.join("events.jsonl"))?;
            writeln!(
                csv,
                "tick,time_s,state,energy_j,fluid_ml,x_m,y_m,z_m,vx_m_s,vy_m_s,vz_m_s,flight_s,temperature_c,pressure_pa,relative_humidity,air_density_kg_m3,wind_x_m_s,wind_y_m_s,wind_z_m_s,first_solid_distance_m"
            )?;
            let optical_start = Instant::now();
            let mut renderer = Renderer::new(c.clone(), !no_optics);
            let optical_ms = optical_start.elapsed().as_secs_f64() * 1000.0;
            let mut opening = false;
            let mut stable = false;
            let mut closing = false;
            let start = Instant::now();
            let (final_snapshot, events) =
                execute(c.clone(), ticks, &scenario, |snapshot, events| {
                    renderer.observe(snapshot, events)?;
                    csv_row(&mut csv, snapshot)?;
                    for event in events {
                        serde_json::to_writer(&mut event_file, event)?;
                        event_file.write_all(b"\n")?;
                    }
                    let name =
                        if snapshot.state == State::Opening && snapshot.aperture >= 0.4 && !opening
                        {
                            opening = true;
                            Some("opening.png")
                        } else if snapshot.state == State::Stable && !stable {
                            stable = true;
                            Some("stable.png")
                        } else if snapshot.state == State::Collapsing
                            && snapshot.aperture <= 0.6
                            && !closing
                        {
                            closing = true;
                            Some("collapsing.png")
                        } else {
                            None
                        };
                    if let Some(name) = name {
                        renderer
                            .render(snapshot, false)
                            .save_png(&output.join(name), &serde_json::to_string(snapshot)?)?;
                    }
                    if frame_every > 0 && snapshot.tick % frame_every == 0 {
                        renderer.render(snapshot, false).save_png(
                            &output
                                .join("frames")
                                .join(format!("{:08}.png", snapshot.tick)),
                            &serde_json::to_string(snapshot)?,
                        )?;
                    }
                    Ok(())
                })?;
            csv.flush()?;
            event_file.flush()?;
            renderer.render(&final_snapshot, false).save_png(
                &output.join("final.png"),
                &serde_json::to_string(&final_snapshot)?,
            )?;
            let profile = if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            };
            let manifest = Manifest {
                schema_version: 1,
                engine_version: env!("CARGO_PKG_VERSION").into(),
                profile: profile.into(),
                architecture: std::env::consts::ARCH.into(),
                config: c,
                config_toml: text,
                ticks,
                scenario,
                expected_final: serde_json::to_value(&final_snapshot)?,
                expected_events: events,
            };
            serde_json::to_writer_pretty(&mut manifest_file, &manifest)?;
            manifest_file.write_all(b"\n")?;
            manifest_file.flush()?;
            let summary = serde_json::json!({"ticks":ticks,"final":final_snapshot,"event_count":manifest.expected_events.len(),"wall_ms_including_export":start.elapsed().as_secs_f64()*1000.0,"optical_initialization_ms":optical_ms,"optics":renderer.optics.as_ref().map(|m|&m.stats),"profile":profile,"liquid":renderer.liquid.fluid.stats,"hardware_homologated":false});
            write_json(&output.join("summary.json"), &summary)?;
            println!("{}", serde_json::to_string_pretty(&summary)?);
            println!("Artifacts: {}", output.display());
        }
        Action::Render {
            at,
            output,
            no_optics,
        } => {
            let ticks = ticks_for(at, &c)?;
            let scenario = if ticks == 0 {
                Scenario {
                    schema_version: 1,
                    commands: vec![],
                }
            } else {
                Scenario::default()
            };
            let start = Instant::now();
            let mut renderer = Renderer::new(c.clone(), !no_optics);
            let (snapshot, _) = execute(c, ticks, &scenario, |s, events| {
                renderer.observe(s, events)?;
                Ok(())
            })?;
            renderer
                .render(&snapshot, false)
                .save_png(&output, &serde_json::to_string(&snapshot)?)?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"output":output,"snapshot":snapshot,"render_initialization_and_png_ms":start.elapsed().as_secs_f64()*1000.0,"liquid":renderer.liquid.fluid.stats,"optics":renderer.optics.as_ref().map(|m|&m.stats)})
                )?
            );
        }
        Action::Spacetime { at, html } => {
            let ticks = ticks_for(at, &c)?;
            let scenario = if ticks == 0 {
                Scenario {
                    schema_version: 1,
                    commands: vec![],
                }
            } else {
                Scenario::default()
            };
            let player = c
                .player
                .enabled
                .then(|| portal_core::player::Player::new(&c))
                .transpose()?;
            let (snapshot, _) = execute(c.clone(), ticks, &scenario, |_, _| Ok(()))?;
            let view = portal_core::spacetime::view(&c, &snapshot, player.as_ref());
            let json = serde_json::to_string(&view)?;
            if let Some(path) = html {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&path, portal_render::spacetime_page::page(Some(&json)))?;
            }
            println!("{json}");
        }
        Action::Predict {
            launch_time_s,
            speed_sigma,
            angle_sigma_degrees,
        } => {
            if !speed_sigma.is_finite()
                || speed_sigma < 0.0
                || !angle_sigma_degrees.is_finite()
                || !(0.0..=10.0).contains(&angle_sigma_degrees)
            {
                return Err("invalid assumed standard deviations".into());
            }
            use portal_core::{
                math::Vec3,
                physics::{
                    ballistics::predict_wall_impact_at,
                    uncertainty::{central_jacobian, propagate},
                },
            };
            let aim = c.world.aim.normalized().unwrap();
            let helper = if aim.y.abs() < 0.9 { Vec3::Y } else { Vec3::Z };
            let right = aim.cross(helper).normalized().unwrap();
            let up = right.cross(aim);
            let speed = c.fluid.muzzle_speed_m_s;
            let impact_fn = |input: [f64; 3]| {
                let direction = (aim + up * input[1].tan() + right * input[2].tan())
                    .normalized()
                    .unwrap();
                let (_, body) = predict_wall_impact_at(&c, direction, input[0], launch_time_s)?;
                Ok([body.position.x, body.position.y, body.position.z])
            };
            let (flight, body) = predict_wall_impact_at(&c, aim, speed, launch_time_s)?;
            let jacobian =
                central_jacobian([speed, 0.0, 0.0], [speed * 1e-4, 1e-4, 1e-4], impact_fn)?;
            let angle = angle_sigma_degrees.to_radians();
            let covariance = propagate(
                jacobian,
                [
                    [speed_sigma.powi(2), 0.0, 0.0],
                    [0.0, angle.powi(2), 0.0],
                    [0.0, 0.0, angle.powi(2)],
                ],
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"impact_m":body.position,"flight_s":flight,"launch_time_s":launch_time_s,"jacobian_input_units":["m/s","rad pitch","rad yaw"],"jacobian":jacobian,"covariance_m2":covariance,"sigma_position_m":[covariance[0][0].max(0.0).sqrt(),covariance[1][1].max(0.0).sqrt(),covariance[2][2].max(0.0).sqrt()],"assumed_speed_sigma_m_s":speed_sigma,"assumed_angle_sigma_degrees":angle_sigma_degrees,"interpretation":"local first-order sensitivity; assumed independent inputs; not calibrated confidence or complete model error"})
                )?
            );
        }
        Action::Aim {
            from,
            to,
            sight,
            destination,
            display,
        } => {
            let mut c = c;
            // The CLI evaluates the same handheld solution as the desktop device.
            c.handheld.enabled = true;
            let emitter_m = from.unwrap_or(c.world.emitter_m);
            let sight = match (to, sight) {
                (Some(point), _) => point - emitter_m,
                (None, Some(direction)) => direction,
                (None, None) => c.world.aim,
            };
            let mut sim = Simulation::new(c.clone())?;
            if destination >= c.portal.destinations.len() {
                return Err("destination index out of range".into());
            }
            let mut commands = vec![Command::Aim { emitter_m, sight }];
            if destination != 0 {
                commands.push(Command::SelectDestination { index: destination });
            }
            let events = sim.step(&commands);
            if let Some(e) = events
                .iter()
                .find(|e| matches!(e.kind, portal_core::EventKind::CommandRejected { .. }))
            {
                return Err(format!("aim rejected: {}", serde_json::to_string(&e.kind)?).into());
            }
            let s = sim.snapshot();
            let effective = sim.config();
            let assessment = portal_core::firing::assess(effective, s.time_s)?;
            if let Some(path) = &display {
                let mut renderer = Renderer::new(c.clone(), false);
                renderer.observe(&s, &[])?;
                renderer
                    .device_frame(&s)
                    .save_png(path, "Handheld device screen, simulated state")?;
            }
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "device":s.device,
                    "rangefinder":s.first_solid,
                    "scan":s.scan,
                    "fire_solution":s.fire_solution,
                    "launch_direction":s.launch_direction,
                    "muzzle_speed_m_s":s.muzzle_speed_m_s,
                    "real_launch_energy":s.shot_plan,
                    "propellant_kg":s.propellant_kg,
                    "navigation":portal_core::handheld::navigation(effective, s.device, s.destination),
                    "fictional_field_plan":s.energy_plan,
                    "firing_assessment":assessment,
                    "display":display,
                    "interpretation":"known virtual geometry; ideal sensor; simple propulsion model; fictional portal field"
                }))?
            );
        }
        Action::Benchmark { ticks } => {
            if ticks == 0 || ticks > MAX_TICKS {
                return Err("benchmark ticks outside 1..10000000".into());
            }
            let benchmark_config = c.clone();
            let mut resets = 0_u64;
            let mut sim = Simulation::new(c)?;
            let mut samples = Vec::with_capacity(ticks.min(200000) as usize);
            let start = Instant::now();
            for i in 0..ticks {
                if sim.snapshot().state == State::Idle
                    && sim.snapshot().fluid_ml + 1e-8 < benchmark_config.fluid.shot_ml
                {
                    sim = Simulation::new(benchmark_config.clone())?;
                    resets += 1;
                }
                let fire = sim.snapshot().state == State::Idle;
                let command = if fire { &[Command::Fire][..] } else { &[][..] };
                let tick_start = Instant::now();
                std::hint::black_box(sim.step(command));
                // Bound percentile storage; evenly spaced samples if the run is larger.
                if i % (ticks / 200000).max(1) == 0 && samples.len() < 200000 {
                    samples.push(tick_start.elapsed().as_secs_f64() * 1e6);
                }
            }
            let elapsed = start.elapsed().as_secs_f64();
            samples.sort_by(f64::total_cmp);
            let percentile = |q: f64| samples[((samples.len() - 1) as f64 * q) as usize];
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &serde_json::json!({"ticks":ticks,"elapsed_s":elapsed,"ticks_per_second":ticks as f64/elapsed,"median_tick_us":percentile(0.5),"p95_tick_us":percentile(0.95),"p99_tick_us":percentile(0.99),"sample_count":samples.len(),"reservoir_resets":resets,"profile":if cfg!(debug_assertions){"debug"}else{"release"},"scope":"core on current machine; no optics, GPU, Atom or thermal qualification"})
                )?
            );
        }
        Action::Replay { .. } => unreachable!(),
    }
    Ok(())
}
fn approx_json(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value;
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-7 + 1e-12 * a.abs().max(b.abs()),
            _ => false,
        },
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| approx_json(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(k, a)| b.get(k).is_some_and(|b| approx_json(a, b)))
        }
        _ => a == b,
    }
}
fn replay(path: &Path) -> Result<()> {
    let m: Manifest = serde_json::from_str(&fs::read_to_string(path)?)?;
    if m.schema_version != 1 || m.engine_version != env!("CARGO_PKG_VERSION") {
        return Err("unsupported replay schema or engine version".into());
    }
    m.config.validate()?;
    let (snapshot, events) = execute(m.config, m.ticks, &m.scenario, |_, _| Ok(()))?;
    if !approx_json(&serde_json::to_value(&snapshot)?, &m.expected_final)
        || !approx_json(
            &serde_json::to_value(&events)?,
            &serde_json::to_value(&m.expected_events)?,
        )
    {
        return Err("replay diverged from recorded state/events".into());
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"replay_matches":true,"ticks":m.ticks,"events":events.len(),"final":snapshot,"comparison":"same schema/engine; absolute 1e-7 plus relative 1e-12 for numeric fields"})
        )?
    );
    Ok(())
}
