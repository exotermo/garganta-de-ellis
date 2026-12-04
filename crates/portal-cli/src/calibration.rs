use super::{Config, Path, PathBuf, Result, Write, fresh_file, fs, write_json};
use clap::{Args, ValueEnum};
use portal_core::calibration::{self, Dataset, Loss, Options, Parameters, Report, Split};

#[derive(Clone, Copy, ValueEnum)]
pub enum Fit {
    Both,
    Speed,
    Drag,
}
#[derive(Clone, Copy, ValueEnum)]
pub enum Objective {
    LeastSquares,
    Huber,
}
#[derive(Args)]
pub struct CalibrateArgs {
    /// JSON schema v1 with measured positions, times, uncertainty scale and shot-level split.
    #[arg(long)]
    data: PathBuf,
    /// Must be a new directory. Active configuration is never replaced.
    #[arg(long)]
    output: PathBuf,
    #[arg(long, value_enum, default_value_t=Fit::Both)]
    fit: Fit,
    #[arg(long, value_enum, default_value_t=Objective::LeastSquares)]
    loss: Objective,
    /// Huber transition in standardized residual units.
    #[arg(long, default_value_t = 1.5)]
    huber_delta: f64,
    #[arg(long, default_value_t = 1.0)]
    speed_min: f64,
    #[arg(long, default_value_t = 200.0)]
    speed_max: f64,
    #[arg(long, default_value_t = 0.0)]
    drag_min: f64,
    #[arg(long, default_value_t = 3.0)]
    drag_max: f64,
    #[arg(long, default_value_t = 60)]
    iterations: u32,
    #[arg(long, default_value_t = 0.02)]
    max_validation_rmse_m: f64,
    #[arg(long, default_value_t = 0.1)]
    max_validation_volume_rmse_ml: f64,
}
pub fn run(base: &Config, args: &CalibrateArgs) -> Result<()> {
    require_new(&args.output)?;
    if fs::metadata(&args.data)?.len() > 8 * 1024 * 1024 {
        return Err("calibration input exceeds 8 MiB".into());
    }
    let data: Dataset = serde_json::from_str(&fs::read_to_string(&args.data)?)?;
    let options = Options {
        parameters: match args.fit {
            Fit::Both => Parameters::Both,
            Fit::Speed => Parameters::Speed,
            Fit::Drag => Parameters::Drag,
        },
        loss: match args.loss {
            Objective::LeastSquares => Loss::LeastSquares,
            Objective::Huber => Loss::Huber,
        },
        huber_delta: args.huber_delta,
        speed_bounds_m_s: [args.speed_min, args.speed_max],
        drag_bounds: [args.drag_min, args.drag_max],
        max_iterations: args.iterations,
        max_validation_rmse_m: args.max_validation_rmse_m,
        max_validation_volume_rmse_ml: args.max_validation_volume_rmse_ml,
    };
    let report = calibration::calibrate(base, &data, &options)?;
    export(&args.output, &data, &report)?;
    finish(&args.output, &report)
}
pub fn demo(base: &Config, output: &Path) -> Result<()> {
    require_new(output)?;
    let (data, truth) = calibration::synthetic_example(base)?;
    let report = calibration::calibrate(base, &data, &Options::default())?;
    export(output, &data, &report)?;
    let mut file = fresh_file(&output.join("synthetic-truth.toml"))?;
    writeln!(
        file,
        "# Synthetic generator truth; never consumed by the optimizer.\n{}",
        truth.to_toml()?
    )?;
    file.flush()?;
    finish(output, &report)
}
fn require_new(output: &Path) -> Result<()> {
    if output.exists() {
        return Err(
            "calibration output must be a new directory; existing results are preserved".into(),
        );
    }
    Ok(())
}
fn export(output: &Path, data: &Dataset, report: &Report) -> Result<()> {
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(output)?;
    write_json(&output.join("observations.json"), data)?;
    write_json(&output.join("report.json"), report)?;
    write_json(
        &output.join("execution.json"),
        &serde_json::json!({
            "schema_version":1,"engine_version":env!("CARGO_PKG_VERSION"),
            "architecture":std::env::consts::ARCH,"os":std::env::consts::OS,
            "note":"Parameter fitting uses fit shots only; validation evaluates held-out complete shots. Synthetic acceptance is not physical calibration."
        }),
    )?;
    let mut baseline = fresh_file(&output.join("base.toml"))?;
    baseline.write_all(report.base_config.to_toml()?.as_bytes())?;
    baseline.flush()?;
    let mut candidate = fresh_file(&output.join("candidate.toml"))?;
    writeln!(
        candidate,
        "# Calibration CANDIDATE; origin={:?}; acceptance_passed={}\n# Physical validity depends on actual observations, model adequacy and the declared operating conditions.\n{}",
        report.data_origin,
        report.acceptance_passed,
        report.candidate_config.to_toml()?
    )?;
    candidate.flush()?;
    let mut csv = fresh_file(&output.join("residuals.csv"))?;
    writeln!(
        csv,
        "shot_id,split,time_s,observed_x_m,observed_y_m,observed_z_m,predicted_x_m,predicted_y_m,predicted_z_m,error_x_m,error_y_m,error_z_m,error_norm_m,sigma_m"
    )?;
    for r in &report.residuals {
        let split = match r.split {
            Split::Fit => "fit",
            Split::Validation => "validation",
        };
        writeln!(
            csv,
            "\"{}\",{},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12},{:.12}",
            r.shot_id.replace('"', "\"\""),
            split,
            r.time_s,
            r.observed_m.x,
            r.observed_m.y,
            r.observed_m.z,
            r.predicted_m.x,
            r.predicted_m.y,
            r.predicted_m.z,
            r.error_m.x,
            r.error_m.y,
            r.error_m.z,
            r.error_m.length(),
            r.sigma_m
        )?;
    }
    csv.flush()?;
    Ok(())
}
fn finish(output: &Path, report: &Report) -> Result<()> {
    println!(
        "{}",
        serde_json::to_string_pretty(&serde_json::json!({
            "output":output,"data_origin":report.data_origin,"acceptance_passed":report.acceptance_passed,
            "experimental_calibration":report.experimental_calibration,
            "muzzle_speed_m_s":report.candidate_config.fluid.muzzle_speed_m_s,
            "drag_coefficient":report.candidate_config.fluid.drag_coefficient,
            "shot_ml":report.candidate_config.fluid.shot_ml,
            "fit_rmse_before_m":report.fit_before.rmse_position_m,"fit_rmse_after_m":report.fit_after.rmse_position_m,
            "validation_rmse_before_m":report.validation_before.rmse_position_m,"validation_rmse_after_m":report.validation_after.rmse_position_m,
            "optimization":report.optimization,"rejection_reasons":report.rejection_reasons,
        }))?
    );
    if !report.acceptance_passed {
        return Err("candidate did not pass calibration gates; report and candidate retained for inspection".into());
    }
    Ok(())
}
