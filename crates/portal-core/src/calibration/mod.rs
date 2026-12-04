//! Offline calibration of the effective free-flight model. Calibration/validation
//! are split by complete shot; held-out data never enter parameter optimization.
mod data;
mod solver;
mod synthetic;
#[cfg(test)]
mod tests;
use crate::{Config, Error, Result, math::Vec3};
pub use data::{Dataset, Observation, Origin, Shot, Split};
use serde::{Deserialize, Serialize};
pub use synthetic::synthetic_example;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Parameters {
    Both,
    Speed,
    Drag,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Loss {
    LeastSquares,
    Huber,
}
#[derive(Debug, Clone, Serialize)]
pub struct Options {
    pub parameters: Parameters,
    pub loss: Loss,
    pub huber_delta: f64,
    pub speed_bounds_m_s: [f64; 2],
    pub drag_bounds: [f64; 2],
    pub max_iterations: u32,
    pub max_validation_rmse_m: f64,
    pub max_validation_volume_rmse_ml: f64,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            parameters: Parameters::Both,
            loss: Loss::LeastSquares,
            huber_delta: 1.5,
            speed_bounds_m_s: [1.0, 200.0],
            drag_bounds: [0.0, 3.0],
            max_iterations: 60,
            max_validation_rmse_m: 0.02,
            max_validation_volume_rmse_ml: 0.1,
        }
    }
}
impl Options {
    fn validate(&self) -> Result<()> {
        let [v0, v1] = self.speed_bounds_m_s;
        let [d0, d1] = self.drag_bounds;
        if ![
            v0,
            v1,
            d0,
            d1,
            self.huber_delta,
            self.max_validation_rmse_m,
            self.max_validation_volume_rmse_ml,
        ]
        .iter()
        .all(|v| v.is_finite())
            || v0 <= 0.0
            || v1 > 1000.0
            || v0 >= v1
            || d0 < 0.0
            || d1 > 100.0
            || d0 >= d1
            || self.huber_delta <= 0.0
            || self.max_validation_rmse_m <= 0.0
            || self.max_validation_volume_rmse_ml <= 0.0
            || !(1..=100).contains(&self.max_iterations)
        {
            return Err(Error("invalid calibration bounds, loss or budget".into()));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Metrics {
    pub shots: usize,
    pub observations: usize,
    pub rmse_position_m: f64,
    pub mean_error_m: f64,
    pub max_error_m: f64,
    pub bias_m: Vec3,
}
#[derive(Debug, Clone, Serialize)]
pub struct VolumeAdjustment {
    pub fit_samples: usize,
    pub mean_ml: f64,
    pub sample_std_ml: f64,
    pub validation_samples: usize,
    pub validation_rmse_ml: Option<f64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Residual {
    pub shot_id: String,
    pub split: Split,
    pub time_s: f64,
    pub observed_m: Vec3,
    pub predicted_m: Vec3,
    pub error_m: Vec3,
    pub sigma_m: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct Optimization {
    pub converged: bool,
    pub termination: String,
    pub iterations: u32,
    pub evaluations: u32,
    pub objective: f64,
    pub identifiable: bool,
    pub jacobian_condition: Option<f64>,
    pub column_correlation: Option<f64>,
    pub parameter_at_bound: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema_version: u32,
    pub data_origin: Origin,
    pub provenance: String,
    pub options: Options,
    pub base_config: Config,
    pub candidate_config: Config,
    pub volume: Option<VolumeAdjustment>,
    pub optimization: Optimization,
    pub fit_before: Metrics,
    pub fit_after: Metrics,
    pub validation_before: Metrics,
    pub validation_after: Metrics,
    pub integration_refinement_max_delta_m: f64,
    pub acceptance_passed: bool,
    pub rejection_reasons: Vec<String>,
    pub experimental_calibration: bool,
    pub residuals: Vec<Residual>,
}

pub fn calibrate(base: &Config, data: &Dataset, options: &Options) -> Result<Report> {
    data.validate(base)?;
    options.validate()?;
    let mut start = base.clone();
    let volumes: Vec<f64> = data
        .shots
        .iter()
        .filter(|s| s.split == Split::Fit)
        .filter_map(|s| s.measured_volume_ml)
        .collect();
    let volume = if volumes.len() >= 2 {
        let mean = volumes.iter().sum::<f64>() / volumes.len() as f64;
        let variance =
            volumes.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (volumes.len() - 1) as f64;
        let held_out: Vec<f64> = data
            .shots
            .iter()
            .filter(|s| s.split == Split::Validation)
            .filter_map(|s| s.measured_volume_ml)
            .collect();
        start.fluid.shot_ml = mean;
        Some(VolumeAdjustment {
            fit_samples: volumes.len(),
            mean_ml: mean,
            sample_std_ml: variance.sqrt(),
            validation_samples: held_out.len(),
            validation_rmse_ml: (!held_out.is_empty()).then(|| {
                (held_out.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / held_out.len() as f64)
                    .sqrt()
            }),
        })
    } else {
        None
    };
    let (candidate, optimization) = solver::fit(&start, data, options)?;
    let (fit_before, _) = measure(base, data, Split::Fit)?;
    let (validation_before, _) = measure(base, data, Split::Validation)?;
    let (fit_after, mut residuals) = measure(&candidate, data, Split::Fit)?;
    let (validation_after, held_out) = measure(&candidate, data, Split::Validation)?;
    residuals.extend(held_out);
    let mut refined = candidate.clone();
    refined.simulation.step_s *= 0.5;
    let mut refinement = 0.0_f64;
    // No fitting is performed with validation data, including this numerical check.
    for shot in &data.shots {
        for (a, b) in data::predict(&candidate, shot)?
            .iter()
            .zip(data::predict(&refined, shot)?)
        {
            refinement = refinement.max((*a - b).length());
        }
    }
    let mut rejection_reasons = Vec::new();
    if !optimization.converged {
        rejection_reasons.push("optimizer_not_converged".into());
    }
    if !optimization.identifiable {
        rejection_reasons.push("parameters_not_identifiable".into());
    }
    if optimization.parameter_at_bound {
        rejection_reasons.push("parameter_at_search_bound".into());
    }
    if validation_after.rmse_position_m > options.max_validation_rmse_m {
        rejection_reasons.push("held_out_rmse_above_limit".into());
    }
    if validation_after.rmse_position_m > validation_before.rmse_position_m + 1e-7 {
        rejection_reasons.push("held_out_error_worsened".into());
    }
    if refinement > 0.001 {
        rejection_reasons.push("integration_refinement_exceeds_1mm".into());
    }
    if let Some(volume) = &volume {
        match volume.validation_rmse_ml {
            None => rejection_reasons.push("volume_validation_missing".into()),
            Some(rmse) if rmse > options.max_validation_volume_rmse_ml => {
                rejection_reasons.push("held_out_volume_rmse_above_limit".into())
            }
            _ => {}
        }
    }
    let acceptance_passed = rejection_reasons.is_empty();
    Ok(Report {
        schema_version: 1,
        data_origin: data.origin,
        provenance: data.provenance.clone(),
        options: options.clone(),
        base_config: base.clone(),
        candidate_config: candidate,
        volume,
        optimization,
        fit_before,
        fit_after,
        validation_before,
        validation_after,
        integration_refinement_max_delta_m: refinement,
        acceptance_passed,
        rejection_reasons,
        experimental_calibration: acceptance_passed && data.origin == Origin::Experimental,
        residuals,
    })
}
fn measure(c: &Config, data: &Dataset, split: Split) -> Result<(Metrics, Vec<Residual>)> {
    let mut rows = Vec::new();
    let mut bias = Vec3::ZERO;
    let mut square = 0.0;
    let mut sum = 0.0;
    let mut max = 0.0_f64;
    let mut shots = 0;
    for shot in data.shots.iter().filter(|s| s.split == split) {
        shots += 1;
        for (predicted, observed) in data::predict(c, shot)?.into_iter().zip(&shot.observations) {
            let error = predicted - observed.position_m;
            let norm = error.length();
            bias += error;
            square += norm * norm;
            sum += norm;
            max = max.max(norm);
            rows.push(Residual {
                shot_id: shot.id.clone(),
                split,
                time_s: observed.time_s,
                observed_m: observed.position_m,
                predicted_m: predicted,
                error_m: error,
                sigma_m: observed.sigma_m,
            });
        }
    }
    let n = rows.len() as f64;
    Ok((
        Metrics {
            shots,
            observations: rows.len(),
            rmse_position_m: (square / n).sqrt(),
            mean_error_m: sum / n,
            max_error_m: max,
            bias_m: bias / n,
        },
        rows,
    ))
}
