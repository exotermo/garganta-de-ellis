use crate::{
    Config, Error, Result,
    math::Vec3,
    physics::ballistics::{Ballistics, Body},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Synthetic,
    Experimental,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Fit,
    Validation,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    /// Seconds from liquid leaving the nozzle, not trigger time.
    pub time_s: f64,
    pub position_m: Vec3,
    /// Positive per-coordinate measurement scale, in metres.
    pub sigma_m: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shot {
    /// Required with time-dependent gusts, on the same simulated time axis as wind.
    #[serde(default)]
    pub launch_time_s: Option<f64>,
    pub id: String,
    pub split: Split,
    pub emitter_m: Vec3,
    pub aim: Vec3,
    pub measured_volume_ml: Option<f64>,
    pub observations: Vec<Observation>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub schema_version: u32,
    pub origin: Origin,
    pub provenance: String,
    pub shots: Vec<Shot>,
}
impl Dataset {
    pub fn validate(&self, c: &Config) -> Result<()> {
        c.validate()?;
        if self.schema_version != 1
            || self.provenance.trim().is_empty()
            || self.provenance.len() > 4096
            || self.shots.len() > 256
        {
            return Err(Error(
                "invalid calibration schema, provenance or shot count".into(),
            ));
        }
        let mut ids = HashSet::new();
        let mut fit = 0;
        let mut validation = 0;
        let mut observations = 0_usize;
        let mut steps = 0.0;
        for shot in &self.shots {
            if shot
                .launch_time_s
                .is_some_and(|v| !v.is_finite() || !(0.0..=1e9).contains(&v))
                || (c.environment.gust_amplitude_m_s.length() > 0.0 && shot.launch_time_s.is_none())
            {
                return Err(Error(
                    "gust calibration requires each shot's valid absolute launch_time_s".into(),
                ));
            }
            if shot.id.trim().is_empty()
                || shot.id.len() > 128
                || shot.id.chars().any(char::is_control)
                || !ids.insert(&shot.id)
            {
                return Err(Error("shot IDs must be nonempty, free of control characters and unique across both splits".into()));
            }
            if !shot.emitter_m.is_finite()
                || shot.emitter_m.length() > 1e6
                || shot.aim.normalized().is_none()
            {
                return Err(Error(format!("invalid emitter/aim for shot {}", shot.id)));
            }
            if shot.observations.is_empty() || shot.observations.len() > 1024 {
                return Err(Error(format!(
                    "shot {} needs 1..1024 observations",
                    shot.id
                )));
            }
            if shot
                .measured_volume_ml
                .is_some_and(|v| !v.is_finite() || v <= 0.0 || v > c.fluid.capsule_ml)
            {
                return Err(Error(format!("invalid measured volume for {}", shot.id)));
            }
            match shot.split {
                Split::Fit => fit += 1,
                Split::Validation => validation += 1,
            }
            let mut previous = -1.0;
            for sample in &shot.observations {
                if !sample.time_s.is_finite()
                    || sample.time_s <= 0.0
                    || sample.time_s <= previous
                    || sample.time_s > c.simulation.max_flight_s
                    || !sample.position_m.is_finite()
                    || sample.position_m.length() > 1e6
                    || !sample.sigma_m.is_finite()
                    || !(1e-6..=1000.0).contains(&sample.sigma_m)
                {
                    return Err(Error(format!(
                        "invalid time, position or sigma in shot {}",
                        shot.id
                    )));
                }
                previous = sample.time_s;
            }
            observations += shot.observations.len();
            steps += previous / c.simulation.step_s + shot.observations.len() as f64;
        }
        if fit < 2 || validation < 1 {
            return Err(Error(
                "calibration requires at least 2 complete fit shots and 1 held-out validation shot"
                    .into(),
            ));
        }
        if observations > 10000 || steps > 200000.0 {
            return Err(Error(
                "calibration data exceed observation/integration budget".into(),
            ));
        }
        let volumes = self
            .shots
            .iter()
            .filter(|s| s.split == Split::Fit && s.measured_volume_ml.is_some())
            .count();
        if volumes == 1 {
            return Err(Error(
                "volume adjustment requires at least two fit-shot volume measurements (or none)"
                    .into(),
            ));
        }
        Ok(())
    }
}
/// Free-flight sampling: no wall, portal or contact model is inferred from observations.
/// Each observation must precede the real first impact; the virtual test wall is irrelevant.
pub(super) fn predict(c: &Config, shot: &Shot) -> Result<Vec<Vec3>> {
    let mut shot_config = c.clone();
    shot_config.world.emitter_m = shot.emitter_m;
    let model = Ballistics::from_config(&shot_config);
    let mut body = Body {
        position: shot.emitter_m,
        velocity: shot
            .aim
            .normalized()
            .ok_or_else(|| Error("invalid shot aim".into()))?
            * c.fluid.muzzle_speed_m_s,
    };
    let mut now = 0.0;
    let mut positions = Vec::with_capacity(shot.observations.len());
    for observation in &shot.observations {
        while now < observation.time_s - 1e-14 {
            let step = c.simulation.step_s.min(observation.time_s - now);
            if !model.step_is_resolved(body, step) {
                return Err(Error(format!("under-resolved drag in shot {}", shot.id)));
            }
            body = model.advance_at(body, step, shot.launch_time_s.unwrap_or(0.0) + now);
            now += step;
            if !body.position.is_finite() || !body.velocity.is_finite() {
                return Err(Error("nonfinite calibration prediction".into()));
            }
        }
        positions.push(body.position);
    }
    Ok(positions)
}
pub(super) fn residuals(c: &Config, data: &Dataset, split: Split) -> Result<Vec<f64>> {
    let mut values = Vec::new();
    for shot in data.shots.iter().filter(|s| s.split == split) {
        for (position, observation) in predict(c, shot)?.into_iter().zip(&shot.observations) {
            let r = (position - observation.position_m) / observation.sigma_m;
            values.extend([r.x, r.y, r.z]);
        }
    }
    Ok(values)
}
