//! Launch propulsion for the fluid dose: fixed speed, regulated CO2 or a spring piston.
//! Equations 47 and 48 in docs/matematica. Real, simple engineering models; they are
//! independent from the fictional field budget and are not calibrated measurements.
use crate::{Config, Error, Result};
use serde::{Deserialize, Serialize};

/// Specific gas constant of CO2, J/(kg K) (R / 44.0095 g/mol).
pub const R_CO2_J_KG_K: f64 = 188.924;
/// Critical point of CO2 used by the Span-Wagner vapor-pressure ancillary equation.
pub const CO2_CRITICAL_T_K: f64 = 304.1282;
pub const CO2_CRITICAL_P_PA: f64 = 7.3773e6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropulsionKind {
    /// `fluid.muzzle_speed_m_s` is used directly (behaviour before 0.8.0).
    Fixed,
    /// A CO2 cartridge feeds a regulator; the gas pushes the dose through a nozzle.
    Co2,
    /// Airsoft-like compressed spring and piston, cocked by the user before each shot.
    Spring,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PropulsionConfig {
    pub kind: PropulsionKind,
    /// Liquid+vapor CO2 initially in the cartridge, grams.
    pub cartridge_g: f64,
    /// Internal cartridge volume, millilitres.
    pub cartridge_volume_ml: f64,
    /// Regulator set point above ambient pressure (gauge), pascals.
    pub regulator_gauge_pa: f64,
    /// Nozzle discharge coefficient, dimensionless; speed is Cd times the Bernoulli speed.
    pub discharge_coefficient: f64,
    /// Gas volume filled per shot in addition to the dose (lines, chamber), millilitres.
    pub dead_volume_ml: f64,
    /// Below this gauge drive pressure the device refuses to fire, pascals.
    pub min_gauge_pa: f64,
    pub spring_rate_n_m: f64,
    pub spring_compression_m: f64,
    /// Fraction of spring energy delivered as dose kinetic energy.
    pub spring_efficiency: f64,
    /// Handheld device mass used for recoil speed, kilograms.
    pub device_mass_kg: f64,
}
impl Default for PropulsionConfig {
    fn default() -> Self {
        Self {
            kind: PropulsionKind::Fixed,
            cartridge_g: 12.0,
            cartridge_volume_ml: 16.0,
            regulator_gauge_pa: 1.0e6,
            discharge_coefficient: 0.95,
            dead_volume_ml: 2.0,
            min_gauge_pa: 1.0e5,
            spring_rate_n_m: 9000.0,
            spring_compression_m: 0.08,
            spring_efficiency: 0.5,
            device_mass_kg: 1.2,
        }
    }
}
impl PropulsionConfig {
    pub fn validate(&self) -> Result<()> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if !ok(self.cartridge_g, 0.0, 1000.0)
            || !ok(self.cartridge_volume_ml, 0.1, 10000.0)
            || !ok(self.regulator_gauge_pa, 1e3, 2e7)
            || !ok(self.discharge_coefficient, 0.05, 1.0)
            || !ok(self.dead_volume_ml, 0.0, 1000.0)
            || !ok(self.min_gauge_pa, 1e3, self.regulator_gauge_pa)
            || !ok(self.spring_rate_n_m, 1.0, 1e7)
            || !ok(self.spring_compression_m, 1e-4, 1.0)
            || !ok(self.spring_efficiency, 0.01, 1.0)
            || !ok(self.device_mass_kg, 0.05, 100.0)
        {
            return Err(Error("invalid propulsion parameters".into()));
        }
        Ok(())
    }
}

/// Saturated vapor pressure of CO2, Pa (Span & Wagner 1996, ancillary eq. 3.13).
/// Valid from the triple point (216.59 K) to the critical point; None outside.
pub fn co2_vapor_pressure_pa(temperature_k: f64) -> Option<f64> {
    if !temperature_k.is_finite() || !(216.59..CO2_CRITICAL_T_K).contains(&temperature_k) {
        return None;
    }
    let tau = 1.0 - temperature_k / CO2_CRITICAL_T_K;
    let sum = -7.060_208_7 * tau + 1.939_121_8 * tau.powf(1.5)
        - 1.646_359_7 * tau.powi(2)
        - 3.299_563_4 * tau.powi(4);
    Some(CO2_CRITICAL_P_PA * (CO2_CRITICAL_T_K / temperature_k * sum).exp())
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ShotPlan {
    pub kind: PropulsionKind,
    /// Pressure available upstream of the regulator, absolute, Pa (CO2 only).
    pub source_pressure_pa: f64,
    /// Absolute pressure behind the dose, Pa (CO2 only).
    pub drive_pressure_pa: f64,
    pub muzzle_speed_m_s: f64,
    pub dose_mass_kg: f64,
    pub kinetic_j: f64,
    /// Hydraulic work Δp·V (CO2) or stored spring energy (spring), J.
    pub input_work_j: f64,
    pub loss_j: f64,
    pub gas_used_kg: f64,
    pub recoil_impulse_n_s: f64,
    pub recoil_speed_m_s: f64,
    /// Whole shots left from propellant alone; None means not limited by propellant.
    pub propellant_shots: Option<u64>,
}
/// Pure shot calculation for the current propellant state. Requires a validated config.
pub fn plan_shot(c: &Config, gas_kg: f64) -> Result<ShotPlan> {
    let p = &c.propulsion;
    let volume = c.fluid.shot_ml * 1e-6;
    let mass = volume * c.fluid.density_kg_m3;
    let ambient = c.environment.pressure_pa;
    let (source, drive, speed, input, gas_used) = match p.kind {
        PropulsionKind::Fixed => {
            let v = c.fluid.muzzle_speed_m_s;
            (0.0, 0.0, v, 0.5 * mass * v * v, 0.0)
        }
        PropulsionKind::Co2 => {
            let (source, drive, gas) = co2_shot(c, gas_kg)
                .ok_or_else(|| Error("propellant depleted: drive pressure below minimum".into()))?;
            (
                source,
                drive,
                p.discharge_coefficient * (2.0 * (drive - ambient) / c.fluid.density_kg_m3).sqrt(),
                (drive - ambient) * volume,
                gas,
            )
        }
        PropulsionKind::Spring => {
            let stored = 0.5 * p.spring_rate_n_m * p.spring_compression_m.powi(2);
            let speed = (2.0 * p.spring_efficiency * stored / mass).sqrt();
            (0.0, 0.0, speed, stored, 0.0)
        }
    };
    if !speed.is_finite() || !(1e-3..=1000.0).contains(&speed) {
        return Err(Error(format!(
            "propulsion speed {speed} m/s outside (0.001,1000]"
        )));
    }
    let kinetic = 0.5 * mass * speed * speed;
    let propellant_shots = (p.kind == PropulsionKind::Co2).then(|| {
        let mut left = gas_kg;
        let mut shots = 0;
        while shots < 100000 {
            match plan_shot_gas(c, left) {
                Some(used) if used <= left + 1e-12 => {
                    left -= used;
                    shots += 1;
                }
                _ => break,
            }
        }
        shots
    });
    Ok(ShotPlan {
        kind: p.kind,
        source_pressure_pa: source,
        drive_pressure_pa: drive,
        muzzle_speed_m_s: speed,
        dose_mass_kg: mass,
        kinetic_j: kinetic,
        input_work_j: input,
        loss_j: (input - kinetic).max(0.0),
        gas_used_kg: gas_used,
        recoil_impulse_n_s: mass * speed,
        recoil_speed_m_s: mass * speed / p.device_mass_kg,
        propellant_shots,
    })
}
/// One regulated CO2 shot: (cartridge pressure, drive pressure, gas used), or None
/// when the drive pressure is below `min_gauge_pa`. Isothermal at ambient temperature.
fn co2_shot(c: &Config, gas_kg: f64) -> Option<(f64, f64, f64)> {
    let p = &c.propulsion;
    let rt = R_CO2_J_KG_K * (c.environment.temperature_c + 273.15);
    let cartridge = p.cartridge_volume_ml * 1e-6;
    let shot = (c.fluid.shot_ml + p.dead_volume_ml) * 1e-6;
    let m = gas_kg.max(0.0);
    let ideal = m * rt / cartridge;
    let regulator = c.environment.pressure_pa + p.regulator_gauge_pa;
    let (source, available) = match co2_vapor_pressure_pa(rt / R_CO2_J_KG_K) {
        // Liquid reserve: evaporation holds the saturation pressure during the shot.
        Some(sat) if ideal >= sat => (sat, sat),
        // Vapor only (or supercritical): cartridge and shot volume equalize.
        _ => (ideal, m * rt / (cartridge + shot)),
    };
    let drive = available.min(regulator);
    let gas = (drive * shot / rt).min(m);
    (drive - c.environment.pressure_pa >= p.min_gauge_pa).then_some((source, drive, gas))
}
fn plan_shot_gas(c: &Config, gas_kg: f64) -> Option<f64> {
    co2_shot(c, gas_kg).map(|(.., gas)| gas)
}
