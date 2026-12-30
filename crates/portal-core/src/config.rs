//! Versioned configuration, validated before any integrator or allocation is started.
use crate::{Error, Result, math::Vec3};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub schema_version: u32,
    pub simulation: SimulationConfig,
    pub earth: EarthConfig,
    pub environment: crate::environment::EnvironmentConfig,
    pub firing: crate::firing::FiringPolicy,
    pub fluid: FluidConfig,
    pub device: DeviceConfig,
    pub propulsion: crate::propulsion::PropulsionConfig,
    pub handheld: crate::handheld::HandheldConfig,
    pub portal: PortalConfig,
    pub network: crate::network::NetworkConfig,
    pub player: crate::player::PlayerConfig,
    pub world: WorldConfig,
    pub render: RenderConfig,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SimulationConfig {
    pub step_s: f64,
    pub max_flight_s: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EarthConfig {
    pub gravity_m_s2: f64,
    pub mass_kg: f64,
    pub radius_m: f64,
    pub air_density_kg_m3: f64,
    pub wind_m_s: Vec3,
    pub gravity_model: GravityModel,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GravityModel {
    Uniform,
    Central,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FluidConfig {
    pub capsule_ml: f64,
    pub shot_ml: f64,
    pub density_kg_m3: f64,
    pub muzzle_speed_m_s: f64,
    pub drag_coefficient: f64,
    pub consistency_pa_sn: f64,
    pub flow_index: f64,
    /// Herschel–Bulkley yield stress; 0 keeps the plain power law. Visual liquid only.
    pub yield_stress_pa: f64,
    /// Liquid–air surface tension for the jet breakup and splash criteria. Visual only.
    pub surface_tension_n_m: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DeviceConfig {
    pub initial_energy_j: f64,
    pub capacity_j: f64,
    pub reactor_power_w: f64,
    pub efficiency: f64,
    pub auxiliary_power_w: f64,
    pub fire_threshold_j: f64,
    pub firing_cost_j: f64,
    pub opening_cost_j: f64,
    pub drain_power_w: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PortalConfig {
    pub height_m: f64,
    pub width_m: f64,
    pub stability_s: f64,
    pub opening_s: f64,
    pub collapse_s: f64,
    pub destinations: Vec<String>,
    /// Project rule (hypothesis): near an edge the opening may slide into the wall, as long
    /// as the fluid mark stays inside the elliptical opening, `anchor_margin_m` from its rim.
    /// Off keeps the opening centered on the mark (behaviour before 0.10.0).
    pub slide_to_fit: bool,
    pub anchor_margin_m: f64,
    /// Project rule (hypothesis): which faces accept an opening; `any` adds the ground and
    /// the faces of the solid boxes to the target wall.
    pub surfaces: crate::opening::PortalSurfaces,
    /// Project rule: how many portals may be open at once. A new shot does not close the
    /// open ones; past this count the oldest starts collapsing (`portal_limit`).
    pub max_open: usize,
    /// Project rule (hypothesis, family 57): the mark is the jet's cross-section cast along
    /// the shot onto the scene, so it folds over edges and stretches with the incidence.
    /// Any face but the outside of the wall accepts it, and the body crosses any wet face.
    pub drape: bool,
    /// Floor of `cos θ` in the stretch `1/cos θ` (grazing shots).
    pub min_incidence_cos: f64,
    /// Film thickness `h_p` of the mark, `A = V/h_p`; 0 keeps the area `π·W·H/4`.
    pub film_thickness_m: f64,
    /// How far along the shot the mark reaches from the impact; 0 uses `b·(1 + tan θ)`.
    pub drape_depth_m: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorldConfig {
    pub wall_solid: bool,
    pub obstacles: Vec<crate::scene::SolidBox>,
    pub emitter_m: Vec3,
    pub aim: Vec3,
    pub wall_center_m: Vec3,
    pub wall_normal: Vec3,
    pub wall_width_m: f64,
    pub wall_height_m: f64,
    pub ground_y_m: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RenderConfig {
    pub rift: crate::rift_settings::RiftSettings,
    pub liquid: crate::liquid_settings::LiquidSettings,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub optical_width: u32,
    pub optical_height: u32,
    pub throat_radius_m: f64,
    pub camera_distance_m: f64,
    pub fov_y_degrees: f64,
    pub ray_step: f64,
    pub ray_cutoff: f64,
    pub max_ray_steps: u32,
}
impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            step_s: 1.0 / 240.0,
            max_flight_s: 3.0,
        }
    }
}
impl Default for EarthConfig {
    fn default() -> Self {
        Self {
            gravity_m_s2: 9.80665,
            mass_kg: 5.9722e24,
            radius_m: 6.371e6,
            air_density_kg_m3: 1.225,
            wind_m_s: Vec3::ZERO,
            gravity_model: GravityModel::Uniform,
        }
    }
}
impl Default for FluidConfig {
    fn default() -> Self {
        Self {
            capsule_ml: 120.0,
            shot_ml: 15.0,
            density_kg_m3: 1200.0,
            muzzle_speed_m_s: 40.0,
            drag_coefficient: 0.47,
            consistency_pa_sn: 0.8,
            flow_index: 1.6,
            yield_stress_pa: 0.0,
            surface_tension_n_m: 0.072,
        }
    }
}
impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            initial_energy_j: 0.0,
            capacity_j: 3e8,
            reactor_power_w: 5e6,
            efficiency: 1.0,
            auxiliary_power_w: 0.0,
            fire_threshold_j: 1e7,
            firing_cost_j: 5e5,
            opening_cost_j: 1e6,
            drain_power_w: 1e5,
        }
    }
}
impl Default for PortalConfig {
    fn default() -> Self {
        Self {
            height_m: 1.90,
            width_m: 0.90,
            stability_s: 60.0,
            opening_s: 1.5,
            collapse_s: 2.0,
            destinations: vec!["ALPHA".into(), "BETA".into(), "GAMMA".into()],
            slide_to_fit: false,
            anchor_margin_m: 0.10,
            surfaces: crate::opening::PortalSurfaces::TargetWall,
            max_open: 8,
            drape: false,
            min_incidence_cos: 0.2,
            film_thickness_m: 0.0,
            drape_depth_m: 0.0,
        }
    }
}
impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            wall_solid: true,
            obstacles: Vec::new(),
            emitter_m: Vec3::new(0.0, 1.3, 0.0),
            aim: Vec3::Z,
            wall_center_m: Vec3::new(0.0, 1.5, 4.0),
            wall_normal: Vec3::new(0.0, 0.0, -1.0),
            wall_width_m: 4.0,
            wall_height_m: 3.0,
            ground_y_m: 0.0,
        }
    }
}
impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            rift: crate::rift_settings::RiftSettings::default(),
            liquid: crate::liquid_settings::LiquidSettings::default(),
            width: 320,
            height: 240,
            fps: 30,
            optical_width: 96,
            optical_height: 96,
            throat_radius_m: 0.95,
            camera_distance_m: 2.85,
            fov_y_degrees: 60.0,
            ray_step: 0.02,
            ray_cutoff: 40.0,
            max_ray_steps: 16000,
        }
    }
}
impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: 1,
            simulation: SimulationConfig::default(),
            earth: EarthConfig::default(),
            environment: crate::environment::EnvironmentConfig::default(),
            firing: crate::firing::FiringPolicy::default(),
            fluid: FluidConfig::default(),
            device: DeviceConfig::default(),
            propulsion: crate::propulsion::PropulsionConfig::default(),
            handheld: crate::handheld::HandheldConfig::default(),
            portal: PortalConfig::default(),
            network: crate::network::NetworkConfig::default(),
            player: crate::player::PlayerConfig::default(),
            world: WorldConfig::default(),
            render: RenderConfig::default(),
        }
    }
}

impl Config {
    pub fn from_toml(input: &str) -> Result<Self> {
        let c: Self = toml::from_str(input).map_err(|e| Error(format!("invalid TOML: {e}")))?;
        c.validate()?;
        Ok(c)
    }
    pub fn to_toml(&self) -> Result<String> {
        toml::to_string_pretty(self).map_err(|e| Error(e.to_string()))
    }
    pub fn validate(&self) -> Result<()> {
        self.player.validate()?;
        self.network.validate(self)?;
        self.render.rift.validate()?;
        self.propulsion.validate()?;
        self.handheld.validate()?;
        let check = |ok: bool, name: &str| {
            if ok {
                Ok(())
            } else {
                Err(Error(format!("invalid configuration: {name}")))
            }
        };
        let range =
            |v: f64, lo: f64, hi: f64, name: &str| check(v.is_finite() && v >= lo && v <= hi, name);
        check(self.schema_version == 1, "schema_version must be 1")?;
        range(
            self.simulation.step_s,
            1e-5,
            0.05,
            "simulation.step_s in [1e-5,0.05]",
        )?;
        range(
            self.simulation.max_flight_s,
            self.simulation.step_s,
            60.0,
            "simulation.max_flight_s",
        )?;
        let e = &self.earth;
        range(e.gravity_m_s2, 0.0, 100.0, "earth.gravity_m_s2")?;
        range(e.mass_kg, 1.0, 1e30, "earth.mass_kg")?;
        range(e.radius_m, 1.0, 1e10, "earth.radius_m")?;
        range(e.air_density_kg_m3, 0.0, 100.0, "earth.air_density_kg_m3")?;
        check(
            e.wind_m_s.is_finite() && e.wind_m_s.length() <= 1000.0,
            "earth.wind_m_s",
        )?;
        let f = &self.fluid;
        self.environment.validate(self)?;
        self.firing.validate()?;
        crate::scene::validate(self)?;
        range(f.capsule_ml, 1e-3, 1e6, "fluid.capsule_ml")?;
        range(f.shot_ml, 1e-6, f.capsule_ml, "fluid.shot_ml")?;
        range(f.density_kg_m3, 1.0, 1e5, "fluid.density_kg_m3")?;
        range(f.muzzle_speed_m_s, 1e-3, 1000.0, "fluid.muzzle_speed_m_s")?;
        range(f.drag_coefficient, 0.0, 100.0, "fluid.drag_coefficient")?;
        range(f.consistency_pa_sn, 1e-12, 1e12, "fluid.consistency_pa_sn")?;
        range(f.flow_index, 0.1, 5.0, "fluid.flow_index")?;
        range(f.yield_stress_pa, 0.0, 1e4, "fluid.yield_stress_pa")?;
        range(
            f.surface_tension_n_m,
            1e-3,
            1.0,
            "fluid.surface_tension_n_m",
        )?;
        let d = &self.device;
        range(d.capacity_j, 1.0, 1e18, "device.capacity_j")?;
        range(
            d.initial_energy_j,
            0.0,
            d.capacity_j,
            "device.initial_energy_j",
        )?;
        range(
            d.fire_threshold_j,
            1.0,
            d.capacity_j,
            "device.fire_threshold_j",
        )?;
        range(d.reactor_power_w, 1e-6, 1e15, "device.reactor_power_w")?;
        range(d.efficiency, 0.0, 1.0, "device.efficiency")?;
        range(d.auxiliary_power_w, 0.0, 1e15, "device.auxiliary_power_w")?;
        check(
            d.reactor_power_w * d.efficiency > d.auxiliary_power_w,
            "charging net power must be positive",
        )?;
        range(
            d.firing_cost_j,
            0.0,
            d.fire_threshold_j,
            "device.firing_cost_j",
        )?;
        range(
            d.opening_cost_j,
            0.0,
            d.fire_threshold_j - d.firing_cost_j,
            "device.opening_cost_j",
        )?;
        range(d.drain_power_w, 0.0, 1e15, "device.drain_power_w")?;
        let p = &self.portal;
        range(p.height_m, 0.01, 100.0, "portal.height_m")?;
        range(p.width_m, 0.01, 100.0, "portal.width_m")?;
        range(p.stability_s, 0.01, 3600.0, "portal.stability_s")?;
        range(p.opening_s, 1e-4, 60.0, "portal.opening_s")?;
        range(p.collapse_s, 1e-4, 60.0, "portal.collapse_s")?;
        range(
            p.anchor_margin_m,
            0.0,
            0.5 * p.width_m.min(p.height_m),
            "portal.anchor_margin_m",
        )?;
        check((1..=8).contains(&p.max_open), "portal.max_open in 1..=8")?;
        range(p.min_incidence_cos, 0.05, 1.0, "portal.min_incidence_cos")?;
        check(
            p.film_thickness_m == 0.0 || (1e-7..=1e-2).contains(&p.film_thickness_m),
            "portal.film_thickness_m is 0 or in [1e-7, 1e-2] m",
        )?;
        check(
            p.drape_depth_m == 0.0 || (0.01..=10.0).contains(&p.drape_depth_m),
            "portal.drape_depth_m is 0 or in [0.01, 10] m",
        )?;
        check(
            !p.destinations.is_empty() && p.destinations.len() <= 16,
            "portal.destinations length",
        )?;
        check(
            p.destinations.iter().all(|s| {
                !s.trim().is_empty()
                    && s.len() <= 32
                    && s.chars().all(|c| c.is_ascii_graphic() || c == ' ')
            }),
            "destination names: ASCII, 1..32 bytes",
        )?;
        let w = &self.world;
        for (v, name) in [
            (w.emitter_m, "world.emitter_m"),
            (w.wall_center_m, "world.wall_center_m"),
        ] {
            check(v.is_finite() && v.length() <= 1e6, name)?;
        }
        check(
            w.aim.is_finite() && w.aim.normalized().is_some(),
            "world.aim must be finite/nonzero",
        )?;
        check(
            w.wall_normal.is_finite() && w.wall_normal.normalized().is_some(),
            "world.wall_normal must be finite/nonzero",
        )?;
        range(w.wall_width_m, 0.01, 1000.0, "world.wall_width_m")?;
        range(w.wall_height_m, 0.01, 1000.0, "world.wall_height_m")?;
        range(w.ground_y_m, -1e5, 1e5, "world.ground_y_m")?;
        check(w.emitter_m.y > w.ground_y_m, "emitter must be above ground")?;
        check(
            (w.emitter_m - w.wall_center_m)
                .dot(w.wall_normal.normalized().unwrap())
                .abs()
                > 1e-6,
            "emitter cannot start on wall plane",
        )?;
        let r = &self.render;
        r.liquid.validate()?;
        check(
            (160..=1280).contains(&r.width) && (120..=960).contains(&r.height),
            "render dimensions",
        )?;
        check((1..=120).contains(&r.fps), "render.fps")?;
        check(
            (8..=256).contains(&r.optical_width) && (8..=256).contains(&r.optical_height),
            "render optical dimensions",
        )?;
        range(r.throat_radius_m, 1e-3, 1e4, "render.throat_radius_m")?;
        range(
            r.camera_distance_m,
            r.throat_radius_m * 0.01,
            r.throat_radius_m * 20.0,
            "render.camera_distance_m",
        )?;
        range(r.fov_y_degrees, 5.0, 150.0, "render.fov_y_degrees")?;
        range(r.ray_step, 1e-4, 0.1, "render.ray_step")?;
        range(r.ray_cutoff, 21.0, 1000.0, "render.ray_cutoff")?;
        check(
            (100..=200000).contains(&r.max_ray_steps),
            "render.max_ray_steps",
        )?;
        Ok(())
    }
}
