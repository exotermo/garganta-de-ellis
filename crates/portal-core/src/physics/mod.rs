//! Equations 01–09, 14–18 and 22–23 in docs/matematica.
pub mod ballistics;
pub mod optics;
pub mod uncertainty;
use crate::{Error, Result};

pub const G: f64 = 6.67430e-11;
pub const C: f64 = 299_792_458.0;
pub const STANDARD_GRAVITY: f64 = 9.80665;
/// Positive dimensional scale only, not a physical portal-creation energy.
pub fn energy_scale_j(throat_radius_m: f64) -> f64 {
    throat_radius_m * C.powi(4) / G
}
pub fn power_law_viscosity(k: f64, n: f64, shear_rate: f64) -> Result<f64> {
    if !k.is_finite()
        || k <= 0.0
        || !n.is_finite()
        || n <= 0.0
        || !shear_rate.is_finite()
        || shear_rate <= 0.0
    {
        return Err(Error(
            "viscosity requires positive finite K, n and shear rate".into(),
        ));
    }
    let value = k * shear_rate.powf(n - 1.0);
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error("viscosity overflow".into()))
    }
}
pub fn ideal_muzzle_speed(pressure_pa: f64, density_kg_m3: f64) -> Result<f64> {
    if !pressure_pa.is_finite()
        || pressure_pa < 0.0
        || !density_kg_m3.is_finite()
        || density_kg_m3 <= 0.0
    {
        return Err(Error(
            "Bernoulli requires nonnegative pressure and positive density".into(),
        ));
    }
    let value = (2.0 * pressure_pa / density_kg_m3).sqrt();
    if value.is_finite() {
        Ok(value)
    } else {
        Err(Error("Bernoulli overflow".into()))
    }
}
/// Ideal direct ToF principle; commercial samples should already be calibrated.
pub fn tof_distance(propagation_m_s: f64, roundtrip_s: f64) -> Result<f64> {
    let value = propagation_m_s * roundtrip_s * 0.5;
    if propagation_m_s.is_finite()
        && propagation_m_s > 0.0
        && roundtrip_s.is_finite()
        && roundtrip_s >= 0.0
        && value.is_finite()
    {
        Ok(value)
    } else {
        Err(Error("invalid time-of-flight inputs".into()))
    }
}
