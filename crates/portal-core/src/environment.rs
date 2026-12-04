//! Uniform local atmosphere and deterministic gusts. No measured weather or fluid thermal law.
use crate::{Config, Error, Result, math::Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AirDensityModel {
    Fixed,
    MoistIdealGas,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weather {
    Clear,
    Rain,
    Fog,
    Snow,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    Indoor,
    Outdoor,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EnvironmentConfig {
    pub air_density_model: AirDensityModel,
    pub temperature_c: f64,
    pub pressure_pa: f64,
    /// Relative humidity as a fraction, referenced to liquid water, also below zero Celsius.
    pub relative_humidity: f64,
    pub setting: Setting,
    pub weather: Weather,
    /// Liquid-equivalent rate; an operating condition, not a force law.
    pub precipitation_mm_h: f64,
    pub visibility_m: f64,
    pub gust_amplitude_m_s: Vec3,
    pub gust_period_s: f64,
    pub gust_phase_rad: f64,
}
impl Default for EnvironmentConfig {
    fn default() -> Self {
        Self {
            air_density_model: AirDensityModel::Fixed,
            temperature_c: 20.0,
            pressure_pa: 101325.0,
            relative_humidity: 0.5,
            setting: Setting::Outdoor,
            weather: Weather::Clear,
            precipitation_mm_h: 0.0,
            visibility_m: 10000.0,
            gust_amplitude_m_s: Vec3::ZERO,
            gust_period_s: 2.0,
            gust_phase_rad: 0.0,
        }
    }
}
/// NPL Magnus approximation over liquid water, Pa; project domain -40..60 Celsius.
pub fn saturation_pressure_pa(temperature_c: f64) -> f64 {
    611.2 * (17.62 * temperature_c / (243.12 + temperature_c)).exp()
}
impl EnvironmentConfig {
    pub fn density_kg_m3(&self, fixed: f64) -> f64 {
        if self.air_density_model == AirDensityModel::Fixed {
            return fixed;
        }
        let t = self.temperature_c + 273.15;
        let vapor = self.relative_humidity * saturation_pressure_pa(self.temperature_c);
        (self.pressure_pa - vapor) / (287.05 * t) + vapor / (461.5 * t)
    }
    pub fn wind_at(&self, mean: Vec3, time_s: f64) -> Vec3 {
        mean + self.gust_amplitude_m_s
            * (std::f64::consts::TAU * time_s / self.gust_period_s + self.gust_phase_rad).sin()
    }
    pub fn validate(&self, c: &Config) -> Result<()> {
        let valid = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if !valid(self.temperature_c, -40.0, 60.0)
            || !valid(self.pressure_pa, 20000.0, 110000.0)
            || !valid(self.relative_humidity, 0.0, 1.0)
            || !valid(self.precipitation_mm_h, 0.0, 1000.0)
            || !valid(self.visibility_m, 0.0, 1e6)
            || !valid(self.gust_period_s, 0.05, 3600.0)
            || !valid(self.gust_phase_rad, -1000.0, 1000.0)
            || !self.gust_amplitude_m_s.is_finite()
            || self.gust_amplitude_m_s.length() + c.earth.wind_m_s.length() > 1000.0
        {
            return Err(Error("invalid environment: temperature, pressure, humidity, weather, visibility or gust bounds".into()));
        }
        if self.relative_humidity * saturation_pressure_pa(self.temperature_c) >= self.pressure_pa {
            return Err(Error(
                "water vapor partial pressure must be below total pressure".into(),
            ));
        }
        if self.gust_amplitude_m_s.length() > 0.0 && c.simulation.step_s > self.gust_period_s / 32.0
        {
            return Err(Error(
                "gust needs at least 32 integration steps per period".into(),
            ));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct EnvironmentSnapshot {
    pub temperature_c: f64,
    pub pressure_pa: f64,
    pub relative_humidity: f64,
    pub density_model: AirDensityModel,
    pub air_density_kg_m3: f64,
    pub setting: Setting,
    pub weather: Weather,
    pub precipitation_mm_h: f64,
    pub visibility_m: f64,
    pub wind_m_s: Vec3,
    pub wind_upper_bound_m_s: f64,
}
pub fn snapshot(c: &Config, time_s: f64) -> EnvironmentSnapshot {
    let e = &c.environment;
    EnvironmentSnapshot {
        temperature_c: e.temperature_c,
        pressure_pa: e.pressure_pa,
        relative_humidity: e.relative_humidity,
        density_model: e.air_density_model,
        air_density_kg_m3: e.density_kg_m3(c.earth.air_density_kg_m3),
        setting: e.setting,
        weather: e.weather,
        precipitation_mm_h: e.precipitation_mm_h,
        visibility_m: e.visibility_m,
        wind_m_s: e.wind_at(c.earth.wind_m_s, time_s),
        wind_upper_bound_m_s: c.earth.wind_m_s.length() + e.gust_amplitude_m_s.length(),
    }
}
