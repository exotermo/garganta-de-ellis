//! Paired mouths, virtual navigation and an explicitly fictional energy policy.
use crate::{Config, Error, Result, domain::Reason, geodesy::GeoPoint, math::Vec3};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct FieldLedger {
    pub deposited_j: f64,
    pub conversion_loss_j: f64,
    pub stored_j: f64,
    pub released_to_heat_j: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Destination {
    pub name: String,
    pub position_m: Vec3,
    pub geodetic: Option<GeoPoint>,
    pub normal: Vec3,
    pub up: Vec3,
    pub anchor_confirmed: bool,
    pub clearance_width_m: f64,
    pub clearance_height_m: f64,
}
impl Default for Destination {
    fn default() -> Self {
        Self {
            name: "ALPHA".into(),
            position_m: Vec3::new(0.0, 1.3, 20.0),
            geodetic: None,
            normal: Vec3::Z,
            up: Vec3::Y,
            anchor_confirmed: false,
            clearance_width_m: 2.0,
            clearance_height_m: 3.0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EnergyPolicy {
    pub field_base_j: f64,
    pub field_j_per_m2: f64,
    pub distance_j_per_m: f64,
    pub maintenance_w_per_m2: f64,
    pub delivery_efficiency: f64,
    pub reserve_j: f64,
    pub positive_phase_fraction: f64,
    pub phase_error_rad: f64,
    pub max_phase_error_rad: f64,
    pub max_phase_imbalance: f64,
    pub minimum_specific_field_j_per_kg: f64,
    pub reference_specific_field_j_per_kg: f64,
}
impl Default for EnergyPolicy {
    fn default() -> Self {
        Self {
            field_base_j: 1e6,
            field_j_per_m2: 2e5,
            distance_j_per_m: 10.0,
            maintenance_w_per_m2: 1e4,
            delivery_efficiency: 0.8,
            reserve_j: 1e5,
            positive_phase_fraction: 0.5,
            phase_error_rad: 0.0,
            max_phase_error_rad: 0.2,
            max_phase_imbalance: 0.1,
            minimum_specific_field_j_per_kg: 1e6,
            reference_specific_field_j_per_kg: 1e8,
        }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NetworkConfig {
    pub enabled: bool,
    pub origin: GeoPoint,
    pub destinations: Vec<Destination>,
    pub energy: EnergyPolicy,
}
impl NetworkConfig {
    pub fn validate(&self, c: &Config) -> Result<()> {
        self.origin.validate()?;
        let e = &self.energy;
        for (name, v, lo, hi) in [
            ("field_base_j", e.field_base_j, 0.0, 1e15),
            ("field_j_per_m2", e.field_j_per_m2, 0.0, 1e12),
            ("distance_j_per_m", e.distance_j_per_m, 0.0, 1e9),
            ("maintenance_w_per_m2", e.maintenance_w_per_m2, 0.0, 1e12),
            ("delivery_efficiency", e.delivery_efficiency, 0.001, 1.0),
            ("reserve_j", e.reserve_j, 0.0, 1e15),
            ("max_phase_imbalance", e.max_phase_imbalance, 0.0, 1.0),
            (
                "minimum_specific_field_j_per_kg",
                e.minimum_specific_field_j_per_kg,
                1.0,
                1e30,
            ),
            (
                "reference_specific_field_j_per_kg",
                e.reference_specific_field_j_per_kg,
                1.0,
                1e30,
            ),
            (
                "positive_phase_fraction",
                e.positive_phase_fraction,
                0.0,
                1.0,
            ),
            (
                "phase_error_rad",
                e.phase_error_rad,
                -std::f64::consts::PI,
                std::f64::consts::PI,
            ),
            (
                "max_phase_error_rad",
                e.max_phase_error_rad,
                0.0,
                std::f64::consts::PI,
            ),
        ] {
            if !v.is_finite() || !(lo..=hi).contains(&v) {
                return Err(Error(format!("invalid network.energy.{name}")));
            }
        }
        if self.destinations.len() > 16
            || self.enabled && self.destinations.len() != c.portal.destinations.len()
        {
            return Err(Error(
                "network destination count must match portal.destinations".into(),
            ));
        }
        for (i, d) in self.destinations.iter().enumerate() {
            if d.name != c.portal.destinations.get(i).cloned().unwrap_or_default()
                || !d.position_m.is_finite()
                || d.position_m.length() > 2e7
                || d.geodetic.is_some() && d.position_m != Vec3::ZERO
                || !d.normal.is_finite()
                || !d.up.is_finite()
                || d.normal.length() > 1e6
                || d.up.length() > 1e6
                || d.normal
                    .normalized()
                    .zip(d.up.normalized())
                    .is_none_or(|(n, u)| n.cross(u).length() < 1e-3)
                || !d.clearance_width_m.is_finite()
                || !d.clearance_height_m.is_finite()
                || !(0.01..=1000.0).contains(&d.clearance_width_m)
                || !(0.01..=1000.0).contains(&d.clearance_height_m)
            {
                return Err(Error("invalid network destination pose, name or clearance; geodetic positions require position_m=0".into()));
            }
            if let Some(g) = d.geodetic {
                g.validate()?;
            }
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Mouth {
    pub center_m: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub normal: Vec3,
}
impl Mouth {
    pub fn new(center_m: Vec3, normal: Vec3, up: Vec3) -> Self {
        let normal = normal.normalized().expect("validated mouth normal");
        let right = up.cross(normal).normalized().expect("validated mouth up");
        let up = normal.cross(right);
        Self {
            center_m,
            right,
            up,
            normal,
        }
    }
    pub fn map_direction(self, to: Self, v: Vec3) -> Vec3 {
        to.right * (-v.dot(self.right)) + to.up * v.dot(self.up) + to.normal * (-v.dot(self.normal))
    }
    pub fn map_point(self, to: Self, p: Vec3) -> Vec3 {
        to.center_m + self.map_direction(to, p - self.center_m)
    }
}
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PortalPair {
    pub id: u64,
    pub destination: usize,
    pub entry: Mouth,
    pub exit: Mouth,
    pub aperture: f64,
}
pub fn exit(c: &Config, index: usize) -> Mouth {
    let d = &c.network.destinations[index];
    Mouth::new(
        d.geodetic
            .map_or(d.position_m, |g| g.relative_to(c.network.origin)),
        d.normal,
        d.up,
    )
}
#[derive(Debug, Clone, Serialize)]
pub struct EnergyPlan {
    pub model: &'static str,
    pub destination: usize,
    pub destination_name: String,
    pub exit: Mouth,
    pub separation_chord_m: f64,
    pub aperture_area_m2: f64,
    pub deposited_field_j: f64,
    pub positive_phase_j: f64,
    pub opposite_phase_j: f64,
    pub gross_field_j: f64,
    pub conversion_loss_j: f64,
    pub specific_field_j_per_kg: f64,
    pub phase_error_rad: f64,
    pub maintenance_w: f64,
    pub required_charge_j: f64,
    pub remaining_charge_s: f64,
    pub shot_debit_j: f64,
    pub opening_debit_j: f64,
    pub full_hold_energy_j: f64,
    pub reserve_j: f64,
    pub reasons: Vec<Reason>,
    pub permitted: bool,
}
/// Config/index must be validated. Distance coefficients are policy choices, not GR predictions.
pub fn plan(c: &Config, index: usize, stored_j: f64) -> EnergyPlan {
    let d = &c.network.destinations[index];
    let exit = exit(c, index);
    let p = &c.network.energy;
    let separation_chord_m = (exit.center_m - c.world.emitter_m).length();
    let area = std::f64::consts::PI * c.portal.width_m * c.portal.height_m * 0.25;
    let deposited_field_j =
        p.field_base_j + p.field_j_per_m2 * area + p.distance_j_per_m * separation_chord_m;
    let gross_field_j = deposited_field_j / p.delivery_efficiency;
    let maintenance_w = c.device.drain_power_w + p.maintenance_w_per_m2 * area;
    let shot_debit_j = c.device.firing_cost_j + gross_field_j;
    let full_hold_energy_j = maintenance_w * c.portal.stability_s;
    let required_charge_j = c
        .device
        .fire_threshold_j
        .max(shot_debit_j + c.device.opening_cost_j + full_hold_energy_j + p.reserve_j);
    let mut reasons = vec![];
    if !d.anchor_confirmed {
        reasons.push(Reason::DestinationUnconfirmed);
    }
    if d.clearance_width_m < c.portal.width_m || d.clearance_height_m < c.portal.height_m {
        reasons.push(Reason::ExitSurfaceTooSmall);
    }
    if p.phase_error_rad.abs() > p.max_phase_error_rad
        || (2.0 * p.positive_phase_fraction - 1.0).abs() > p.max_phase_imbalance
    {
        reasons.push(Reason::FieldPhaseMismatch);
    }
    if required_charge_j > c.device.capacity_j {
        reasons.push(Reason::EnergyBudgetExceeded);
    }
    if deposited_field_j / (c.fluid.shot_ml * 1e-6 * c.fluid.density_kg_m3)
        < p.minimum_specific_field_j_per_kg
    {
        reasons.push(Reason::FieldEnergyInsufficient);
    }
    EnergyPlan {
        model: "fictional_configured_policy_not_a_wormhole_energy_prediction",
        destination: index,
        destination_name: d.name.clone(),
        exit,
        separation_chord_m,
        aperture_area_m2: area,
        deposited_field_j,
        positive_phase_j: deposited_field_j * p.positive_phase_fraction,
        opposite_phase_j: deposited_field_j * (1.0 - p.positive_phase_fraction),
        gross_field_j,
        conversion_loss_j: gross_field_j - deposited_field_j,
        specific_field_j_per_kg: deposited_field_j
            / (c.fluid.shot_ml * 1e-6 * c.fluid.density_kg_m3),
        phase_error_rad: p.phase_error_rad,
        maintenance_w,
        required_charge_j,
        remaining_charge_s: (required_charge_j - stored_j).max(0.0)
            / (c.device.reactor_power_w * c.device.efficiency - c.device.auxiliary_power_w),
        shot_debit_j,
        opening_debit_j: c.device.opening_cost_j,
        full_hold_energy_j,
        reserve_j: p.reserve_j,
        permitted: reasons.is_empty(),
        reasons,
    }
}
