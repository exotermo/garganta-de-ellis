//! Where the opening goes on the face the fluid mark landed on. A project rule, not physics:
//! the field is fictional. With `portal.surfaces = "target_wall"` only the configured wall
//! accepts an opening (the rule up to 0.10.0); with `"any"` the ground and the faces of the
//! solid boxes accept one too.
use crate::{
    Config,
    math::Vec3,
    network::Mouth,
    physics::ballistics::Wall,
    scene::{self, Surface},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PortalSurfaces {
    #[default]
    TargetWall,
    Any,
}

/// Placed opening: center on the face, outward face normal and the long (height) axis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Opening {
    pub center_m: Vec3,
    pub normal: Vec3,
    pub up: Vec3,
}
impl Opening {
    pub fn mouth(&self) -> Mouth {
        Mouth::new(self.center_m, self.normal, self.up)
    }
}

/// Step of the search for the nearest fitting center on faces other than the target wall.
pub const SEARCH_STEP_M: f64 = 0.02;

pub fn accepts(c: &Config, surface: Surface) -> bool {
    match surface {
        Surface::TargetWall => true,
        Surface::Ground | Surface::Obstacle { .. } => {
            c.portal.drape || c.portal.surfaces == PortalSurfaces::Any
        }
        Surface::OutsideWall => false,
    }
}

/// Outward normal and long axis of an opening on `surface` at `point`. On a vertical face
/// the long axis is the world vertical; on a horizontal face (ground, box top) it follows
/// the horizontal direction of the shot `heading`.
pub fn frame(c: &Config, surface: Surface, point: Vec3, heading: Vec3) -> Option<(Vec3, Vec3)> {
    let level = |n: Vec3| {
        let h = Vec3::new(heading.x, 0.0, heading.z)
            .normalized()
            .unwrap_or(Vec3::Z);
        (n, h)
    };
    match surface {
        Surface::TargetWall => {
            let w = Wall::from_config(c);
            Some((w.normal, w.up))
        }
        Surface::Ground => Some(level(Vec3::Y)),
        Surface::Obstacle { index } => {
            let n = scene::box_normal(point, c.world.obstacles.get(index)?);
            Some(if n.y.abs() > 0.5 {
                level(n)
            } else {
                (n, Vec3::Y)
            })
        }
        Surface::OutsideWall => None,
    }
}

/// Opening anchored at the fluid mark `point`, or None when no placement fits.
///
/// The target wall keeps the exact rule of family 52. On the other faces the ellipse of
/// half axes `(a, b)` must stay inside the face (box faces) and clear of the solids that
/// stand on it (box footprints and the wall base on the ground). Without
/// `portal.slide_to_fit` it is centered on the mark. With it, the nearest fitting center
/// is searched on a `SEARCH_STEP_M` grid among those that keep the mark inside the ellipse
/// with half axes reduced by `anchor_margin_m`.
pub fn opening(c: &Config, surface: Surface, point: Vec3, heading: Vec3) -> Option<Opening> {
    if !accepts(c, surface) || !point.is_finite() {
        return None;
    }
    if c.portal.drape {
        // Molded mark (family 57): it always fits; centered on the mark, in the local frame.
        let normal = crate::drape::surface_normal(c, surface, point)?;
        let drape = crate::drape::Drape::new(c, point, normal, heading)?;
        let local = drape.local_mouth(point, normal);
        return Some(Opening {
            center_m: point,
            normal,
            up: local.up,
        });
    }
    let (normal, up) = frame(c, surface, point, heading)?;
    if surface == Surface::TargetWall {
        let center_m = Wall::from_config(c).opening_center(c, point)?;
        return Some(Opening {
            center_m,
            normal,
            up,
        });
    }
    let mouth = Mouth::new(point, normal, up);
    let face = Face::new(c, surface, mouth)?;
    let (a, b) = (c.portal.width_m * 0.5, c.portal.height_m * 0.5);
    let place = |x: f64, y: f64| Opening {
        center_m: point + mouth.right * x + mouth.up * y,
        normal,
        up: mouth.up,
    };
    if face.fits([0.0, 0.0], a, b) {
        return Some(place(0.0, 0.0));
    }
    if !c.portal.slide_to_fit {
        return None;
    }
    let (ax, ay) = (a - c.portal.anchor_margin_m, b - c.portal.anchor_margin_m);
    if ax <= 0.0 || ay <= 0.0 {
        return None;
    }
    let (nx, ny) = (
        (ax / SEARCH_STEP_M).floor() as i64,
        (ay / SEARCH_STEP_M).floor() as i64,
    );
    let mut best: Option<(f64, [f64; 2])> = None;
    for j in -ny..=ny {
        for i in -nx..=nx {
            let (dx, dy) = (i as f64 * SEARCH_STEP_M, j as f64 * SEARCH_STEP_M);
            let d2 = dx * dx + dy * dy;
            if (dx / ax).powi(2) + (dy / ay).powi(2) > 1.0 + 1e-12
                || best.is_some_and(|(b, _)| d2 >= b)
            {
                continue;
            }
            // The mark is at the origin; the center sits at minus the offset.
            if face.fits([-dx, -dy], a, b) {
                best = Some((d2, [-dx, -dy]));
            }
        }
    }
    best.map(|(_, [x, y])| place(x, y))
}

/// A face in the 2D frame of the mouth (x along `right`, y along `up`, origin at the mark):
/// an optional convex boundary the ellipse must stay inside, and convex blockers it must
/// not touch.
struct Face {
    boundary: Option<Vec<[f64; 2]>>,
    blockers: Vec<Vec<[f64; 2]>>,
}
impl Face {
    fn new(c: &Config, surface: Surface, mouth: Mouth) -> Option<Self> {
        let flat = |p: Vec3| {
            let d = p - mouth.center_m;
            [d.dot(mouth.right), d.dot(mouth.up)]
        };
        match surface {
            Surface::Ground => {
                let g = c.world.ground_y_m;
                let mut blockers = Vec::new();
                for b in &c.world.obstacles {
                    if b.min_m.y <= g + 1e-6 && b.max_m.y > g {
                        blockers.push(
                            [
                                Vec3::new(b.min_m.x, g, b.min_m.z),
                                Vec3::new(b.max_m.x, g, b.min_m.z),
                                Vec3::new(b.max_m.x, g, b.max_m.z),
                                Vec3::new(b.min_m.x, g, b.max_m.z),
                            ]
                            .map(flat)
                            .to_vec(),
                        );
                    }
                }
                let w = Wall::from_config(c);
                let bottom = w.center.y - w.height * 0.5 * w.up.y.abs();
                if c.world.wall_solid && bottom <= g + 1e-6 && w.normal.y.abs() < 1e-9 {
                    let base = Vec3::new(w.center.x, g, w.center.z);
                    let half = w.right * (w.width * 0.5);
                    blockers.push(vec![flat(base - half), flat(base + half)]);
                }
                Some(Self {
                    boundary: None,
                    blockers,
                })
            }
            Surface::Obstacle { index } => {
                let b = c.world.obstacles.get(index)?;
                let n = mouth.normal;
                let (lo, hi) = (b.min_m, b.max_m);
                // The four corners of the face whose outward normal is `n`.
                let corners: Vec<Vec3> = if n.x.abs() > 0.5 {
                    let x = if n.x > 0.0 { hi.x } else { lo.x };
                    vec![
                        Vec3::new(x, lo.y, lo.z),
                        Vec3::new(x, hi.y, lo.z),
                        Vec3::new(x, hi.y, hi.z),
                        Vec3::new(x, lo.y, hi.z),
                    ]
                } else if n.y.abs() > 0.5 {
                    let y = if n.y > 0.0 { hi.y } else { lo.y };
                    vec![
                        Vec3::new(lo.x, y, lo.z),
                        Vec3::new(hi.x, y, lo.z),
                        Vec3::new(hi.x, y, hi.z),
                        Vec3::new(lo.x, y, hi.z),
                    ]
                } else {
                    let z = if n.z > 0.0 { hi.z } else { lo.z };
                    vec![
                        Vec3::new(lo.x, lo.y, z),
                        Vec3::new(hi.x, lo.y, z),
                        Vec3::new(hi.x, hi.y, z),
                        Vec3::new(lo.x, hi.y, z),
                    ]
                };
                Some(Self {
                    boundary: Some(corners.into_iter().map(flat).collect()),
                    blockers: Vec::new(),
                })
            }
            _ => None,
        }
    }
    /// Whether the ellipse of half axes `(a, b)` centered at `center` fits the face.
    fn fits(&self, center: [f64; 2], a: f64, b: f64) -> bool {
        let unit = |p: [f64; 2]| [(p[0] - center[0]) / a, (p[1] - center[1]) / b];
        if let Some(boundary) = &self.boundary
            && (!contains(boundary, center) || touches(boundary, unit))
        {
            return false;
        }
        self.blockers.iter().all(|blocker| {
            !touches(blocker, unit) && !(blocker.len() > 2 && contains(blocker, center))
        })
    }
}
/// Whether any edge of the polygon (or the single segment) enters the unit disc once its
/// points are mapped by `unit` into the ellipse's normalized frame. Touching is allowed.
fn touches(polygon: &[[f64; 2]], unit: impl Fn([f64; 2]) -> [f64; 2]) -> bool {
    let n = polygon.len();
    let edges = if n == 2 { 1 } else { n };
    (0..edges).any(|k| {
        let (p, q) = (unit(polygon[k]), unit(polygon[(k + 1) % n]));
        segment_distance(p, q) < 1.0 - 1e-12
    })
}
/// Distance from the origin to the segment pq.
fn segment_distance(p: [f64; 2], q: [f64; 2]) -> f64 {
    let d = [q[0] - p[0], q[1] - p[1]];
    let len2 = d[0] * d[0] + d[1] * d[1];
    let t = if len2 > 0.0 {
        (-(p[0] * d[0] + p[1] * d[1]) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p[0] + t * d[0]).hypot(p[1] + t * d[1])
}
/// Point in a convex polygon of either winding.
fn contains(polygon: &[[f64; 2]], p: [f64; 2]) -> bool {
    let n = polygon.len();
    let mut sign = 0.0;
    for k in 0..n {
        let (a, b) = (polygon[k], polygon[(k + 1) % n]);
        let cross = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        if cross.abs() < 1e-12 {
            continue;
        }
        if sign == 0.0 {
            sign = cross.signum();
        } else if cross.signum() != sign {
            return false;
        }
    }
    true
}
