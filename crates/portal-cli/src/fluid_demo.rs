use super::{Config, PathBuf, Result, Write, fresh_file, fs, write_json};
use clap::Args;
use portal_core::{math::Vec3, scene::SolidBox};
use portal_render::{liquid::Fluid, liquid_surface};

#[derive(Args)]
pub struct DemoArgs {
    #[arg(long, default_value = "output/fluids/demo")]
    output: PathBuf,
    #[arg(long, default_value_t = 512)]
    particles: usize,
    #[arg(long, default_value_t = 1.0)]
    seconds: f64,
    #[arg(long, default_value_t = 24)]
    frames: u32,
    #[arg(long, default_value_t = 640)]
    width: u32,
    #[arg(long, default_value_t = 480)]
    height: u32,
}
pub fn run(mut c: Config, args: &DemoArgs) -> Result<()> {
    if !(16..=1024).contains(&args.particles)
        || !args.seconds.is_finite()
        || !(0.05..=2.0).contains(&args.seconds)
        || !(2..=90).contains(&args.frames)
        || !(160..=960).contains(&args.width)
        || !(120..=720).contains(&args.height)
    {
        return Err("fluid-demo: particle/frame/duration/resolution budget exceeded".into());
    }
    if args.output.exists() {
        return Err("fluid demo needs a new output directory".into());
    }
    c.render.width = args.width;
    c.render.liquid.enabled = true;
    c.render.height = args.height;
    c.render.liquid.max_particles = c.render.liquid.max_particles.max(args.particles);
    c.render.liquid.camera_position_m = Vec3::new(0.40, 0.48, -0.55);
    c.render.liquid.camera_target_m = Vec3::new(0.02, 0.06, 0.01);
    c.render.liquid.lifetime_s = 10.0;
    c.world.wall_solid = false;
    c.world.ground_y_m = 0.0;
    c.firing.enabled = false;
    c.earth.air_density_kg_m3 = 0.0;
    c.environment.air_density_model = portal_core::environment::AirDensityModel::Fixed;
    c.world.obstacles = vec![
        SolidBox {
            id: "left_rim".into(),
            min_m: Vec3::new(-0.25, 0.0, -0.25),
            max_m: Vec3::new(-0.22, 0.09, 0.25),
        },
        SolidBox {
            id: "right_rim".into(),
            min_m: Vec3::new(0.22, 0.0, -0.25),
            max_m: Vec3::new(0.25, 0.09, 0.25),
        },
        SolidBox {
            id: "front_rim".into(),
            min_m: Vec3::new(-0.22, 0.0, -0.25),
            max_m: Vec3::new(0.22, 0.09, -0.22),
        },
        SolidBox {
            id: "back_rim".into(),
            min_m: Vec3::new(-0.22, 0.0, 0.22),
            max_m: Vec3::new(0.22, 0.09, 0.25),
        },
    ];
    c.validate()?;
    let spacing = 0.018;
    let mut fluid = Fluid::new(c.render.liquid.clone(), spacing * spacing * spacing)?;
    let side = (args.particles as f64).cbrt().ceil() as usize;
    for i in 0..args.particles {
        let x = i % side;
        let y = i / side % side;
        let z = i / (side * side);
        fluid.add(
            Vec3::new(
                -0.08 + (x as f64 - (side - 1) as f64 * 0.5) * spacing,
                0.18 + y as f64 * spacing,
                (z as f64 - (side - 1) as f64 * 0.5) * spacing,
            ),
            Vec3::new(0.8, -0.25, 0.15),
            0.0,
        )?;
    }
    if let Some(parent) = args.output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(&args.output)?;
    let start = std::time::Instant::now();
    let h = 1.0 / 480.0;
    let ticks = (args.seconds / h).ceil() as u64;
    let mut tick = 0;
    let mut coverage = Vec::new();
    for frame in 0..args.frames {
        let target = ticks * u64::from(frame) / u64::from(args.frames - 1);
        while tick < target {
            fluid.step(&c, tick as f64 * h, h)?;
            tick += 1;
        }
        let mut image = liquid_surface::render(&c, &fluid, args.width, args.height, false);
        coverage.push(image.fluid_pixels);
        image
            .frame
            .text(12, 12, "POSITION BASED FLUID / CPU", [205, 234, 241]);
        image.frame.text(
            12,
            28,
            &format!("N={}  T={:.3} S", fluid.particles.len(), tick as f64 * h),
            [125, 221, 202],
        );
        image.frame.save_png(
            &args.output.join(format!("surface-{frame:04}.png")),
            "Visual PBF test; screen-space liquid, not calibrated physical fluid",
        )?;
        if frame == args.frames - 1 {
            liquid_surface::render(&c, &fluid, args.width, args.height, true)
                .frame
                .save_png(
                    &args.output.join("particles-final.png"),
                    "Unfiltered particle view of the same liquid state",
                )?;
        }
    }
    let mut csv = fresh_file(&args.output.join("particles-final.csv"))?;
    writeln!(csv, "particle,x_m,y_m,z_m,vx_m_s,vy_m_s,vz_m_s,age_s")?;
    for (i, p) in fluid.particles.iter().enumerate() {
        writeln!(
            csv,
            "{i},{},{},{},{},{},{},{}",
            p.position.x,
            p.position.y,
            p.position.z,
            p.velocity.x,
            p.velocity.y,
            p.velocity.z,
            p.age_s
        )?;
    }
    csv.flush()?;
    let report = serde_json::json!({"schema_version":1,"engine_version":env!("CARGO_PKG_VERSION"),"origin":"synthetic_visual_fluid_test","physical_calibration":false,"solver":"compression-only PBF with poly6/spiky kernels, spatial hashing, artificial pressure, artistic cohesion and XSPH","rendering":"screen-space depth/thickness, bilateral smoothing, normals, dielectric Fresnel, Snell refraction approximation, Beer-Lambert absorption, GGX highlight","config":c,"particles":fluid.stats,"particle_volume_m3":fluid.particle_volume_m3,"nominal_total_volume_m3":fluid.particle_volume_m3*fluid.particles.len() as f64,"step_s":h,"ticks":ticks,"frames":args.frames,"fluid_pixels_per_frame":coverage,"wall_seconds_including_export":start.elapsed().as_secs_f64(),"note":"Standalone visual tank, independent of device dose and calibrated impact. No GPU/Atom performance qualification."});
    write_json(&args.output.join("report.json"), &report)?;
    println!(
        "{}",
        serde_json::to_string_pretty(
            &serde_json::json!({"output":args.output,"particles":fluid.stats,"frames":args.frames,"physical_calibration":false,"wall_seconds":start.elapsed().as_secs_f64()})
        )?
    );
    Ok(())
}
