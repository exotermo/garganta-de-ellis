//! GPU lens/rupture controls; these do not define a stress-energy tensor.
use crate::{Error, Result};
use serde::{Deserialize, Serialize};

/// How light bends around an open mouth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiftLens {
    /// Ellis throat deflection `α = 2K(a/b) − π` outside the mouth (family 58).
    #[default]
    Ellis,
    /// The regularized phase screen of family 40 (artistic, before 0.12.0).
    Artistic,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RiftSettings {
    pub enabled: bool,
    pub lens: RiftLens,
    /// Ellis lens: mouth semi-axis over the throat radius, `ρ = throat_ratio·r/a` (hypothesis).
    pub throat_ratio: f64,
    /// Dimensionless regularized phase-screen potential amplitude.
    pub strength: f64,
    pub core_radius: f64,
    pub falloff_radius: f64,
    pub twist: f64,
    pub ripple: f64,
    pub slit_width_ratio: f64,
    pub depth: f64,
}
impl Default for RiftSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            lens: RiftLens::Ellis,
            throat_ratio: 2.0,
            strength: 0.18,
            core_radius: 0.28,
            falloff_radius: 2.4,
            twist: 0.055,
            ripple: 0.035,
            slit_width_ratio: 0.08,
            depth: 0.45,
        }
    }
}
impl RiftSettings {
    pub fn validate(&self) -> Result<()> {
        for (name, value, lo, hi) in [
            ("throat_ratio", self.throat_ratio, 1.05, 8.0),
            ("strength", self.strength, 0.0, 0.4),
            ("core_radius", self.core_radius, 0.1, 1.0),
            ("falloff_radius", self.falloff_radius, 1.2, 4.0),
            ("twist", self.twist, 0.0, 0.2),
            ("ripple", self.ripple, 0.0, 0.15),
            ("slit_width_ratio", self.slit_width_ratio, 0.02, 1.0),
            ("depth", self.depth, 0.0, 1.5),
        ] {
            if !value.is_finite() || !(lo..=hi).contains(&value) {
                return Err(Error(format!(
                    "invalid render.rift.{name}: expected [{lo},{hi}]"
                )));
            }
        }
        Ok(())
    }
}
