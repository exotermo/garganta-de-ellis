//! Known virtual geometry. Straight-ray ranging and curved-flight contacts are distinct queries.
use crate::{
    Config, Error, Result,
    math::Vec3,
    physics::ballistics::{Ballistics, Body, Wall},
};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SolidBox {
    pub id: String,
    pub min_m: Vec3,
    pub max_m: Vec3,
}
impl SolidBox {
    pub fn contains(&self, p: Vec3) -> bool {
        p.x >= self.min_m.x - 1e-9
            && p.x <= self.max_m.x + 1e-9
            && p.y >= self.min_m.y - 1e-9
            && p.y <= self.max_m.y + 1e-9
            && p.z >= self.min_m.z - 1e-9
            && p.z <= self.max_m.z + 1e-9
    }
    fn ray_distance(&self, o: Vec3, d: Vec3) -> Option<f64> {
        let mut near = 0.0_f64;
        let mut far = f64::INFINITY;
        for (o, d, lo, hi) in [
            (o.x, d.x, self.min_m.x, self.max_m.x),
            (o.y, d.y, self.min_m.y, self.max_m.y),
            (o.z, d.z, self.min_m.z, self.max_m.z),
        ] {
            if d.abs() < 1e-14 {
                if o < lo || o > hi {
                    return None;
                }
                continue;
            }
            let a = (lo - o) / d;
            let b = (hi - o) / d;
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return None;
            }
        }
        (far >= 0.0).then_some(near)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Surface {
    TargetWall,
    Ground,
    Obstacle { index: usize },
    OutsideWall,
}
#[derive(Debug, Clone, Serialize)]
pub struct RangeHit {
    pub surface: Surface,
    pub distance_m: f64,
    pub position_m: Vec3,
}
#[derive(Debug, Clone, Copy)]
pub struct Contact {
    pub surface: Surface,
    pub dt_s: f64,
    pub body: Body,
}

pub fn validate(c: &Config) -> Result<()> {
    let mut ids = std::collections::HashSet::new();
    if c.world.obstacles.len() > 32 {
        return Err(Error("at most 32 solid boxes are supported".into()));
    }
    for b in &c.world.obstacles {
        let size = b.max_m - b.min_m;
        if b.id.trim().is_empty()
            || b.id.len() > 64
            || b.id.chars().any(char::is_control)
            || !ids.insert(&b.id)
            || !b.min_m.is_finite()
            || !b.max_m.is_finite()
            || b.min_m.length() > 1e6
            || b.max_m.length() > 1e6
            || size.x < 0.001 - 1e-9
            || size.y < 0.001 - 1e-9
            || size.z < 0.001 - 1e-9
        {
            return Err(Error("invalid solid box ID or bounds".into()));
        }
    }
    Ok(())
}
/// Outward normal of the box face nearest to `p` (ties: −x, +x, −y, +y, −z, +z).
pub fn box_normal(p: Vec3, b: &SolidBox) -> Vec3 {
    [
        ((p.x - b.min_m.x).abs(), Vec3::new(-1.0, 0.0, 0.0)),
        ((p.x - b.max_m.x).abs(), Vec3::new(1.0, 0.0, 0.0)),
        ((p.y - b.min_m.y).abs(), -Vec3::Y),
        ((p.y - b.max_m.y).abs(), Vec3::Y),
        ((p.z - b.min_m.z).abs(), -Vec3::Z),
        ((p.z - b.max_m.z).abs(), Vec3::Z),
    ]
    .into_iter()
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .unwrap()
    .1
}
/// Distance along a normalized aim ray to the first known solid surface. None is not zero.
pub fn range(c: &Config, origin: Vec3, aim: Vec3) -> Option<RangeHit> {
    if !origin.is_finite() {
        return None;
    }
    let direction = aim.normalized()?;
    let wall = Wall::from_config(c);
    let mut best: Option<RangeHit> = None;
    let mut add = |surface, distance: f64| {
        if distance.is_finite()
            && distance >= 0.0
            && best.as_ref().is_none_or(|b| distance < b.distance_m)
        {
            best = Some(RangeHit {
                surface,
                distance_m: distance,
                position_m: origin + direction * distance,
            });
        }
    };
    // Deterministic ties: ground, then obstacle list order, then target wall.
    if direction.y.abs() > 1e-14 {
        add(
            Surface::Ground,
            (c.world.ground_y_m - origin.y) / direction.y,
        );
    }
    for (index, b) in c.world.obstacles.iter().enumerate() {
        if let Some(d) = b.ray_distance(origin, direction) {
            add(Surface::Obstacle { index }, d);
        }
    }
    let denom = direction.dot(wall.normal);
    if c.world.wall_solid && denom.abs() > 1e-14 {
        let distance = (wall.center - origin).dot(wall.normal) / denom;
        if distance >= 0.0 && wall.fits(origin + direction * distance, 0.0, 0.0) {
            add(Surface::TargetWall, distance);
        }
    }
    best
}
/// First event in a step, with RK4 plane-root refinement. OutsideWall ends the
/// target attempt, preserving the original finite-wall miss semantics; it is not a solid hit.
pub fn first_contact(
    c: &Config,
    model: &Ballistics,
    body: Body,
    time_s: f64,
    h: f64,
) -> Option<Contact> {
    let mut best: Option<Contact> = None;
    let mut add = |surface, hit: Option<(f64, Body)>| {
        if let Some((dt_s, body)) = hit
            && best.is_none_or(|b| dt_s < b.dt_s)
        {
            best = Some(Contact {
                surface,
                dt_s,
                body,
            });
        }
    };
    add(
        Surface::Ground,
        model.crossing_at(
            body,
            h,
            Vec3::new(0.0, c.world.ground_y_m, 0.0),
            Vec3::Y,
            time_s,
        ),
    );
    for (index, b) in c.world.obstacles.iter().enumerate() {
        if b.contains(body.position) {
            add(Surface::Obstacle { index }, Some((0.0, body)));
            continue;
        }
        for (point, normal) in [
            (b.min_m, Vec3::new(1.0, 0.0, 0.0)),
            (b.max_m, Vec3::new(1.0, 0.0, 0.0)),
            (b.min_m, Vec3::Y),
            (b.max_m, Vec3::Y),
            (b.min_m, Vec3::Z),
            (b.max_m, Vec3::Z),
        ] {
            let hit = model
                .crossing_at(body, h, point, normal, time_s)
                // The normal coordinate already satisfies the refined plane root.
                // Test the other two axes without rejecting root-time rounding error.
                .filter(|(_, body)| {
                    let p = body.position;
                    (normal.x != 0.0 || (p.x >= b.min_m.x - 1e-9 && p.x <= b.max_m.x + 1e-9))
                        && (normal.y != 0.0 || (p.y >= b.min_m.y - 1e-9 && p.y <= b.max_m.y + 1e-9))
                        && (normal.z != 0.0 || (p.z >= b.min_m.z - 1e-9 && p.z <= b.max_m.z + 1e-9))
                });
            add(Surface::Obstacle { index }, hit);
        }
    }
    if c.world.wall_solid {
        let wall = Wall::from_config(c);
        if let Some(hit) = model.crossing_at(body, h, wall.center, wall.normal, time_s) {
            let surface = if wall.fits(hit.1.position, 0.0, 0.0) {
                Surface::TargetWall
            } else {
                Surface::OutsideWall
            };
            add(surface, Some(hit));
        }
    }
    best
}
