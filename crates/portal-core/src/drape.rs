//! Opening molded to the terrain (family 57). A project rule, not physics: the field is
//! fictional. The mark is the elliptical cross-section of the jet, in the plane Π normal to
//! the shot, cast along the shot onto the scene. It folds from a box face onto the ground,
//! wraps edges and stretches with the incidence angle.
//!
//! - Area on a flat face: `A = V/h_p` (dose over film thickness); with `h_p = 0` the profile's
//!   `π·W·H/4` is kept.
//! - Cross-section in Π: `π·a·b = A·cos θ`, `b/a = H/W`, with `cos θ = max(|d·n|, cos_min)`.
//!   On the face the mark keeps the area `A` and stretches by `1/cos θ` along the shot.
//! - A point X belongs to the mark when its Π coordinates fall in the ellipse, its face looks
//!   at the jet (`n·d < 0`), it lies within `depth` of the mark along the shot, and nothing
//!   blocks the way back toward the device (`−d`). By default `depth = b·(1 + tan θ)`.
use crate::{
    Config,
    math::Vec3,
    network::Mouth,
    physics::ballistics::Wall,
    scene::{self, Surface},
};
use serde::Serialize;

/// Margin that lifts a sample off its own face before the occlusion ray.
const LIFT_M: f64 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Drape {
    /// Mark where the jet hit (center of the cross-section).
    pub center_m: Vec3,
    /// Unit direction of the jet at impact.
    pub direction: Vec3,
    /// Axes of the cross-section plane Π: `up` follows the world vertical (or, shooting
    /// straight down, the world Z), `right = up × (−d)`.
    pub right: Vec3,
    pub up: Vec3,
    /// Semi-axes of the cross-section in Π, at full aperture.
    pub semi_axes_m: [f64; 2],
    /// Farthest distance from the mark along the shot that the mark reaches.
    pub depth_m: f64,
    /// `cos θ` used (after the `portal.min_incidence_cos` floor).
    pub incidence_cos: f64,
}

/// Area of the mark on a flat face.
pub fn mark_area(c: &Config) -> f64 {
    if c.portal.film_thickness_m > 0.0 {
        c.fluid.shot_ml * 1e-6 / c.portal.film_thickness_m
    } else {
        std::f64::consts::PI * c.portal.width_m * c.portal.height_m * 0.25
    }
}

/// Outward normal of `surface` at `point`, or None for the outside of the wall.
pub fn surface_normal(c: &Config, surface: Surface, point: Vec3) -> Option<Vec3> {
    match surface {
        Surface::Ground => Some(Vec3::Y),
        Surface::TargetWall => Some(Wall::from_config(c).normal),
        Surface::Obstacle { index } => {
            Some(scene::box_normal(point, c.world.obstacles.get(index)?))
        }
        Surface::OutsideWall => None,
    }
}

impl Drape {
    /// The mark of a jet moving along `direction` that hits the face of normal `normal`.
    pub fn new(c: &Config, point: Vec3, normal: Vec3, direction: Vec3) -> Option<Self> {
        let d = direction.normalized()?;
        let n = normal.normalized()?;
        if !point.is_finite() {
            return None;
        }
        let cos = d.dot(n).abs().max(c.portal.min_incidence_cos).min(1.0);
        let aspect = c.portal.height_m / c.portal.width_m;
        let a = (mark_area(c) * cos / (std::f64::consts::PI * aspect)).sqrt();
        let b = a * aspect;
        let vertical = Vec3::Y - d * Vec3::Y.dot(d);
        let up = vertical
            .normalized()
            .filter(|_| vertical.length() > 1e-6)
            .unwrap_or_else(|| (Vec3::Z - d * Vec3::Z.dot(d)).normalized().unwrap());
        let mouth = Mouth::new(point, -d, up);
        // A flat face holds the whole stretched mark within `b·tan θ` along the shot; one more
        // `b` lets it fold over an edge.
        let depth_m = if c.portal.drape_depth_m > 0.0 {
            c.portal.drape_depth_m
        } else {
            b * (1.0 + (1.0 - cos * cos).sqrt() / cos)
        };
        Some(Self {
            center_m: point,
            direction: d,
            right: mouth.right,
            up: mouth.up,
            semi_axes_m: [a, b],
            depth_m,
            incidence_cos: cos,
        })
    }
    /// The plane Π as a mouth facing the device.
    pub fn virtual_mouth(&self) -> Mouth {
        Mouth::new(self.center_m, -self.direction, self.up)
    }
    /// Coordinates of `x` in Π, in metres.
    pub fn plane(&self, x: Vec3) -> [f64; 2] {
        let q = x - self.center_m;
        [q.dot(self.right), q.dot(self.up)]
    }
    /// Whether `x` falls in the cross-section scaled by `√aperture`.
    pub fn inside(&self, x: Vec3, aperture: f64) -> bool {
        let s = aperture.max(0.0).sqrt();
        let [u, v] = self.plane(x);
        let [a, b] = self.semi_axes_m;
        s > 0.0 && (u / (a * s)).powi(2) + (v / (b * s)).powi(2) <= 1.0
    }
    /// Whether the point `x` of a face with outward normal `normal` is wet by the mark.
    pub fn covers(&self, c: &Config, x: Vec3, normal: Vec3, aperture: f64) -> bool {
        let along = (x - self.center_m).dot(self.direction);
        if normal.dot(self.direction) >= -1e-6
            || along.abs() > self.depth_m
            || !self.inside(x, aperture)
        {
            return false;
        }
        // Back toward the device, up to the front of the mark.
        let reach = along + self.depth_m;
        scene::range(c, x + normal * LIFT_M, -self.direction)
            .is_none_or(|hit| hit.distance_m >= reach - LIFT_M)
    }
    /// The wet point of the scene on the jet line through Π coordinates `[u, v]`, with
    /// its outward normal, or None where the line misses or the point is not wet.
    pub fn surface_point(&self, c: &Config, uv: [f64; 2], aperture: f64) -> Option<(Vec3, Vec3)> {
        let q = self.center_m + self.right * uv[0] + self.up * uv[1];
        let origin = q - self.direction * self.depth_m;
        let hit = scene::range(c, origin, self.direction)?;
        if hit.distance_m > 2.0 * self.depth_m {
            return None;
        }
        let normal = surface_normal(c, hit.surface, hit.position_m)?;
        self.covers(c, hit.position_m, normal, aperture)
            .then_some((hit.position_m, normal))
    }
    /// Local frame of the mark on a face: the face normal, and `up` from Π projected on it.
    /// Velocities map through this frame, so falling into a floor mark leaves the exit
    /// along its normal.
    pub fn local_mouth(&self, x: Vec3, normal: Vec3) -> Mouth {
        let up = self.up - normal * self.up.dot(normal);
        let up = if up.length() > 1e-6 {
            up
        } else {
            self.right.cross(normal)
        };
        Mouth::new(x, normal, up)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> Config {
        let mut c = Config::default();
        c.world.wall_solid = true;
        c
    }
    #[test]
    fn normal_incidence_keeps_the_profile_ellipse() {
        let c = config();
        let d = Drape::new(&c, Vec3::new(0.0, 1.5, 4.0), -Vec3::Z, Vec3::Z).unwrap();
        assert!((d.semi_axes_m[0] - c.portal.width_m * 0.5).abs() < 1e-12);
        assert!((d.semi_axes_m[1] - c.portal.height_m * 0.5).abs() < 1e-12);
        assert!((d.up - Vec3::Y).length() < 1e-12);
    }
    #[test]
    fn oblique_incidence_keeps_the_area_on_the_face() {
        let c = config();
        let dir = Vec3::new(0.0, -0.5, 3.0_f64.sqrt() * 0.5);
        let d = Drape::new(&c, Vec3::new(0.0, 0.0, 3.0), Vec3::Y, dir).unwrap();
        assert!((d.incidence_cos - 0.5).abs() < 1e-12);
        let [a, b] = d.semi_axes_m;
        let face_area = std::f64::consts::PI * a * b / d.incidence_cos;
        assert!((face_area - mark_area(&c)).abs() < 1e-9);
    }
}
