//! Configurable simulation operating envelope; not a certified physical interlock.
use crate::{
    Config, Error, Result,
    domain::Reason,
    environment::{self, EnvironmentSnapshot, Weather},
    physics::ballistics::{Body, predict_impact_at},
    scene::{self, RangeHit, Surface},
};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FiringPolicy {
    pub enabled: bool,
    pub min_distance_m: f64,
    pub max_distance_m: f64,
    pub min_temperature_c: f64,
    pub max_temperature_c: f64,
    pub max_wind_m_s: f64,
    pub max_precipitation_mm_h: f64,
    pub allow_snow: bool,
}
impl Default for FiringPolicy {
    fn default() -> Self {
        Self {
            enabled: false,
            min_distance_m: 0.25,
            max_distance_m: 30.0,
            min_temperature_c: -10.0,
            max_temperature_c: 45.0,
            max_wind_m_s: 15.0,
            max_precipitation_mm_h: 10.0,
            allow_snow: false,
        }
    }
}
impl FiringPolicy {
    pub fn validate(&self) -> Result<()> {
        let values = [
            self.min_distance_m,
            self.max_distance_m,
            self.min_temperature_c,
            self.max_temperature_c,
            self.max_wind_m_s,
            self.max_precipitation_mm_h,
        ];
        if !values.iter().all(|v| v.is_finite())
            || self.min_distance_m < 0.0
            || self.max_distance_m <= self.min_distance_m
            || self.max_distance_m > 1e6
            || self.min_temperature_c < -40.0
            || self.max_temperature_c > 60.0
            || self.min_temperature_c >= self.max_temperature_c
            || !(0.0..=1000.0).contains(&self.max_wind_m_s)
            || !(0.0..=1000.0).contains(&self.max_precipitation_mm_h)
        {
            return Err(Error("invalid firing policy operating envelope".into()));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct PredictedImpact {
    pub flight_s: f64,
    pub body: Body,
    /// Center of the opening anchored at the predicted mark, if it fits.
    pub opening_center_m: Option<crate::math::Vec3>,
    /// Face of the predicted mark and the placed opening, if it fits.
    pub surface: Surface,
    pub opening: Option<crate::opening::Opening>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Assessment {
    pub time_s: f64,
    pub policy_enabled: bool,
    pub conditions_met: bool,
    pub permitted: bool,
    pub environment: EnvironmentSnapshot,
    pub first_solid: Option<RangeHit>,
    pub predicted_impact: Option<PredictedImpact>,
    pub prediction_error: Option<String>,
    pub reasons: Vec<Reason>,
    pub distance_source: &'static str,
}
/// Pure query; validated config, absolute simulated launch time, no consumption or state changes.
pub fn assess(c: &Config, time_s: f64) -> Result<Assessment> {
    c.validate()?;
    if !time_s.is_finite() || !(0.0..=1e9).contains(&time_s) {
        return Err(Error("assessment time must be in [0,1e9] seconds".into()));
    }
    let p = &c.firing;
    let e = environment::snapshot(c, time_s);
    let mut reasons = Vec::new();
    if e.temperature_c < p.min_temperature_c || e.temperature_c > p.max_temperature_c {
        reasons.push(Reason::TemperatureOutsideEnvelope);
    }
    if e.wind_upper_bound_m_s > p.max_wind_m_s {
        reasons.push(Reason::WindOutsideEnvelope);
    }
    if e.precipitation_mm_h > p.max_precipitation_mm_h
        || (e.weather == Weather::Snow && !p.allow_snow)
    {
        reasons.push(Reason::PrecipitationOutsideEnvelope);
    }
    let first_solid = scene::range(c, c.world.emitter_m, c.world.aim);
    match &first_solid {
        None => reasons.push(Reason::NoSolidTarget),
        Some(hit) => {
            if !crate::opening::accepts(c, hit.surface) {
                reasons.push(Reason::TargetOccluded);
            }
            if hit.distance_m < p.min_distance_m {
                reasons.push(Reason::TargetTooClose);
            }
            if hit.distance_m > p.max_distance_m {
                reasons.push(Reason::TargetTooFar);
            }
            if hit.distance_m > e.visibility_m {
                reasons.push(Reason::VisibilityInsufficient);
            }
        }
    }
    let mut prediction_error = None;
    // A failed environmental/range check needs no expensive trajectory evaluation.
    let predicted_impact = if reasons.is_empty() {
        match predict_impact_at(c, c.world.aim, c.fluid.muzzle_speed_m_s, time_s) {
            Ok((flight_s, body, surface)) => {
                let opening = crate::opening::opening(c, surface, body.position, c.world.aim);
                let opening_center_m = opening.map(|o| o.center_m);
                if opening_center_m.is_none() {
                    reasons.push(Reason::SurfaceTooSmall);
                }
                if (body.position - c.world.emitter_m).length() > p.max_distance_m {
                    reasons.push(Reason::TargetTooFar);
                }
                if (body.position - c.world.emitter_m).length() < p.min_distance_m {
                    reasons.push(Reason::TargetTooClose);
                }
                if (body.position - c.world.emitter_m).length() > e.visibility_m {
                    reasons.push(Reason::VisibilityInsufficient);
                }
                Some(PredictedImpact {
                    flight_s,
                    body,
                    opening_center_m,
                    surface,
                    opening,
                })
            }
            Err(error) => {
                prediction_error = Some(error.0);
                reasons.push(Reason::PredictedMiss);
                None
            }
        }
    } else {
        None
    };
    let conditions_met = reasons.is_empty();
    Ok(Assessment {
        time_s,
        policy_enabled: p.enabled,
        conditions_met,
        permitted: !p.enabled || conditions_met,
        environment: e,
        first_solid,
        predicted_impact,
        prediction_error,
        reasons,
        distance_source: "known_virtual_geometry",
    })
}
