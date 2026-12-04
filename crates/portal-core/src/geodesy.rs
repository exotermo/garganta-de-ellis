//! WGS84 ellipsoid and origin-fixed E/U/N coordinates; not live GPS or a surface geodesic.
use crate::{Error, Result, math::Vec3};
use serde::{Deserialize, Serialize};
pub const WGS84_A_M: f64 = 6_378_137.0;
pub const WGS84_INV_F: f64 = 298.257_223_563;
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GeoPoint {
    pub latitude_degrees: f64,
    pub longitude_degrees: f64,
    pub altitude_m: f64,
}
impl GeoPoint {
    pub fn validate(self) -> Result<()> {
        if !self.latitude_degrees.is_finite()
            || self.latitude_degrees.abs() > 90.0
            || !self.longitude_degrees.is_finite()
            || self.longitude_degrees.abs() > 180.0
            || !self.altitude_m.is_finite()
            || !(-10000.0..=1e6).contains(&self.altitude_m)
        {
            return Err(Error("invalid WGS84 coordinate".into()));
        }
        Ok(())
    }
    pub fn ecef(self) -> Vec3 {
        let lat = self.latitude_degrees.to_radians();
        let lon = self.longitude_degrees.to_radians();
        let f = 1.0 / WGS84_INV_F;
        let e2 = f * (2.0 - f);
        let n = WGS84_A_M / (1.0 - e2 * lat.sin().powi(2)).sqrt();
        Vec3::new(
            (n + self.altitude_m) * lat.cos() * lon.cos(),
            (n + self.altitude_m) * lat.cos() * lon.sin(),
            (n * (1.0 - e2) + self.altitude_m) * lat.sin(),
        )
    }
    /// X=east, Y=up, Z=north in the origin's tangent frame, even for distant coordinates.
    pub fn relative_to(self, origin: Self) -> Vec3 {
        let lat = origin.latitude_degrees.to_radians();
        let lon = origin.longitude_degrees.to_radians();
        let d = self.ecef() - origin.ecef();
        Vec3::new(
            d.dot(Vec3::new(-lon.sin(), lon.cos(), 0.0)),
            d.dot(Vec3::new(
                lat.cos() * lon.cos(),
                lat.cos() * lon.sin(),
                lat.sin(),
            )),
            d.dot(Vec3::new(
                -lat.sin() * lon.cos(),
                -lat.sin() * lon.sin(),
                lat.cos(),
            )),
        )
    }
}
