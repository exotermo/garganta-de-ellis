use portal_core::{
    config::RenderConfig,
    math::Vec3,
    physics::optics::{RayStatus, TraceSettings, trace_ellis},
};
use serde::Serialize;

#[derive(Debug, Copy, Clone)]
pub struct OpticalPixel {
    pub status: RayStatus,
    pub direction: Vec3,
}
#[derive(Debug, Clone, Serialize)]
pub struct OpticalStats {
    pub rays: u64,
    pub transmitted: u64,
    pub reflected: u64,
    pub unresolved: u64,
    pub integration_steps: u64,
    pub max_constraint_error: f64,
}
pub struct OpticalMap {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<OpticalPixel>,
    pub stats: OpticalStats,
}
impl OpticalMap {
    /// Integrates each optical pixel once. Every frame reuses this exact map, without LUT interpolation.
    /// The fixed camera faces inward from +ell; destinations change sky art, not the geometry.
    pub fn build(c: &RenderConfig) -> Self {
        let width = c.optical_width;
        let height = c.optical_height;
        let mut pixels = Vec::with_capacity((width * height) as usize);
        let mut stats = OpticalStats {
            rays: u64::from(width) * u64::from(height),
            transmitted: 0,
            reflected: 0,
            unresolved: 0,
            integration_steps: 0,
            max_constraint_error: 0.0,
        };
        let q = c.camera_distance_m / c.throat_radius_m;
        let radius = (1.0 + q * q).sqrt();
        let tan = (c.fov_y_degrees.to_radians() * 0.5).tan();
        let aspect = f64::from(width) / f64::from(height);
        for y in 0..height {
            for x in 0..width {
                let sx = (2.0 * (f64::from(x) + 0.5) / f64::from(width) - 1.0) * aspect * tan;
                let sy = (1.0 - 2.0 * (f64::from(y) + 0.5) / f64::from(height)) * tan;
                let ray = Vec3::new(sx, sy, -1.0).normalized().unwrap();
                let tangential = (ray.x * ray.x + ray.y * ray.y).sqrt();
                let j = radius * tangential;
                let traced = trace_ellis(q, j, ray.z, TraceSettings::from(c));
                let tangent = if tangential > 1e-12 {
                    Vec3::new(ray.x / tangential, ray.y / tangential, 0.0)
                } else {
                    Vec3::new(1.0, 0.0, 0.0)
                };
                let direction = Vec3::Z * traced.angle.cos() + tangent * traced.angle.sin();
                match traced.status {
                    RayStatus::Destination => stats.transmitted += 1,
                    RayStatus::Source => stats.reflected += 1,
                    _ => stats.unresolved += 1,
                }
                stats.integration_steps += u64::from(traced.steps);
                stats.max_constraint_error =
                    stats.max_constraint_error.max(traced.max_constraint_error);
                pixels.push(OpticalPixel {
                    status: traced.status,
                    direction,
                });
            }
        }
        Self {
            width,
            height,
            pixels,
            stats,
        }
    }
    pub fn color(&self, x: u32, y: u32, destination: usize) -> [u8; 3] {
        let p = self.pixels[(y.min(self.height - 1) * self.width + x.min(self.width - 1)) as usize];
        if matches!(p.status, RayStatus::Unresolved | RayStatus::Invalid) {
            return [170, 45, 160];
        }
        sky_color(p.direction, p.status == RayStatus::Destination, destination)
    }
}
fn sky_color(d: Vec3, other: bool, destination: usize) -> [u8; 3] {
    let longitude = d.x.atan2(d.z);
    let latitude = d.y.clamp(-1.0, 1.0).asin();
    let wave = ((longitude * 3.0 + latitude * 6.0).sin() * 0.5 + 0.5).powi(3);
    let band = (-((latitude + longitude.sin() * 0.2) * 7.0).powi(2)).exp();
    let cell_x = ((longitude + std::f64::consts::PI) * 170.0).floor() as i32;
    let cell_y = ((latitude + std::f64::consts::FRAC_PI_2) * 170.0).floor() as i32;
    let hash = (cell_x as u32).wrapping_mul(0x45d9f3b) ^ (cell_y as u32).wrapping_mul(0x119de1f3);
    let star = if hash.is_multiple_of(211) { 150.0 } else { 0.0 };
    let grid = ((longitude * 12.0).sin().abs() < 0.025 || (latitude * 12.0).sin().abs() < 0.025)
        as u8 as f64
        * 24.0;
    let base = if !other {
        [8.0 + wave * 15.0, 18.0 + band * 40.0, 32.0 + band * 75.0]
    } else {
        match destination % 3 {
            0 => [20.0 + band * 24.0, 35.0 + wave * 85.0, 38.0 + band * 105.0],
            1 => [40.0 + band * 125.0, 20.0 + wave * 55.0, 12.0 + band * 35.0],
            _ => [34.0 + band * 70.0, 15.0 + wave * 25.0, 45.0 + band * 115.0],
        }
    };
    base.map(|c| (c + star + grid).min(255.0) as u8)
}
