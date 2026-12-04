//! Validated nonnegative quantities; configuration conversion is explicit.
use crate::{Error, Result};
macro_rules! quantity {
    ($name:ident, $unit:literal) => {
        #[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
        pub struct $name(f64);
        impl $name {
            pub fn new(value: f64) -> Result<Self> {
                if value.is_finite() && value >= 0.0 {
                    Ok(Self(value))
                } else {
                    Err(Error(format!(
                        "{} must be finite and nonnegative ({})",
                        stringify!($name),
                        $unit
                    )))
                }
            }
            pub const fn get(self) -> f64 {
                self.0
            }
        }
    };
}
quantity!(EnergyJ, "J");
quantity!(VolumeM3, "m³");
quantity!(TimeS, "s");
quantity!(LengthM, "m");
impl VolumeM3 {
    pub fn from_ml(ml: f64) -> Result<Self> {
        Self::new(ml * 1e-6)
    }
    pub fn ml(self) -> f64 {
        self.0 * 1e6
    }
}
