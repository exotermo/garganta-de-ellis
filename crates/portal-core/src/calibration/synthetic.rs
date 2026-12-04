use super::{Config, Dataset, Observation, Origin, Result, Shot, Split, data};
use crate::math::Vec3;

/// Deterministic exercise of the pipeline, not experimental evidence. Truth is
/// returned separately and is never consumed by the fitting routine.
pub fn synthetic_example(base: &Config) -> Result<(Dataset, Config)> {
    let mut truth = base.clone();
    truth.fluid.muzzle_speed_m_s = 46.0;
    truth.fluid.drag_coefficient = 0.68;
    truth.fluid.shot_ml = 18.0;
    truth.validate()?;
    let mut generation = truth.clone();
    generation.simulation.step_s *= 0.5;
    let mut shots = Vec::new();
    let volume_offsets = [-0.03, 0.01, 0.02, 0.0, -0.02, 0.02];
    for (j, offset) in volume_offsets.into_iter().enumerate() {
        let split = if j < 4 { Split::Fit } else { Split::Validation };
        let mut shot = Shot {
            launch_time_s: Some(j as f64 * 0.7),
            id: format!("synthetic-{j}"),
            split,
            emitter_m: Vec3::new(0.1 * j as f64, 1.3 + 0.02 * j as f64, 0.0),
            aim: Vec3::new(0.02 * (j as f64 - 2.0), 0.02 * j as f64, 1.0),
            measured_volume_ml: Some(18.0 + offset),
            observations: (1..=10)
                .map(|i| Observation {
                    time_s: 0.025 * i as f64
                        + if split == Split::Validation {
                            0.007
                        } else {
                            0.0
                        },
                    position_m: Vec3::ZERO,
                    sigma_m: 0.002,
                })
                .collect(),
        };
        let positions = data::predict(&generation, &shot)?;
        for (i, (sample, position)) in shot.observations.iter_mut().zip(positions).enumerate() {
            let phase = (1 + i + 13 * j) as f64;
            sample.position_m =
                position + Vec3::new(phase.sin(), (1.7 * phase).sin(), (2.3 * phase).cos()) * 0.001;
        }
        shots.push(shot);
    }
    let data=Dataset {schema_version:1,origin:Origin::Synthetic,
        provenance:"Rust RK4 free-flight fixture, half-step generation, deterministic 1 mm sinusoidal coordinate perturbations. sigma=2 mm is illustrative, not a measured uncertainty. No apparatus observations.".into(),shots};
    data.validate(base)?;
    Ok((data, truth))
}
