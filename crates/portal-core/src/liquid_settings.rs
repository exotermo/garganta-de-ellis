//! Visual liquid settings. These are independent of calibrated projectile parameters.
use crate::{Error, Result, math::Vec3};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LiquidView {
    Hud,
    Surface,
    Particles,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct LiquidSettings {
    pub enabled: bool,
    pub view: LiquidView,
    pub max_particles: usize,
    pub particles_per_shot: usize,
    pub solver_iterations: u32,
    pub discharge_s: f64,
    pub lifetime_s: f64,
    /// Dimensionless XSPH mixing, not the measured viscosity in Pa s.
    pub viscosity: f64,
    pub cohesion: f64,
    /// Particles that touch the ground, wall or an obstacle wet it and drain as a film.
    pub adhesion: bool,
    pub surface_radius_factor: f64,
    pub smoothing_passes: u32,
    pub index_of_refraction: f64,
    pub absorption_m_inv: Vec3,
    pub roughness: f64,
    pub camera_position_m: Vec3,
    pub camera_target_m: Vec3,
    pub fov_y_degrees: f64,
}
impl Default for LiquidSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            view: LiquidView::Hud,
            max_particles: 1024,
            particles_per_shot: 256,
            solver_iterations: 4,
            discharge_s: 0.035,
            lifetime_s: 2.5,
            viscosity: 0.025,
            cohesion: 0.004,
            adhesion: true,
            surface_radius_factor: 0.95,
            smoothing_passes: 3,
            index_of_refraction: 1.333,
            absorption_m_inv: Vec3::new(8.0, 1.0, 3.0),
            roughness: 0.13,
            camera_position_m: Vec3::new(0.7, 1.65, -0.6),
            camera_target_m: Vec3::new(0.0, 1.2, 2.0),
            fov_y_degrees: 48.0,
        }
    }
}
impl LiquidSettings {
    pub fn validate(&self) -> Result<()> {
        let range = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        let valid = self.max_particles >= 16
            && self.max_particles <= 2048
            && self.particles_per_shot >= 16
            && self.particles_per_shot <= self.max_particles
            && (1..=8).contains(&self.solver_iterations)
            && range(self.discharge_s, 0.005, 0.2)
            && range(self.lifetime_s, 0.1, 10.0)
            && range(self.viscosity, 0.0, 0.1)
            && range(self.cohesion, 0.0, 0.05)
            && range(self.surface_radius_factor, 0.6, 1.5)
            && self.smoothing_passes <= 6
            && range(self.index_of_refraction, 1.0, 2.5)
            && range(self.roughness, 0.04, 1.0)
            && self.absorption_m_inv.is_finite()
            && [
                self.absorption_m_inv.x,
                self.absorption_m_inv.y,
                self.absorption_m_inv.z,
            ]
            .iter()
            .all(|v| (0.0..=200.0).contains(v))
            && self.camera_position_m.is_finite()
            && self.camera_target_m.is_finite()
            && self.camera_position_m.length() < 1e6
            && self.camera_target_m.length() < 1e6
            && (self.camera_target_m - self.camera_position_m)
                .normalized()
                .is_some()
            && range(self.fov_y_degrees, 10.0, 120.0);
        if !valid {
            return Err(Error(
                "invalid render.liquid settings or work budget".into(),
            ));
        }
        Ok(())
    }
}
