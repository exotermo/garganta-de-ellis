//! Handheld device: grip pose, multi-zone rangefinder, fire-control solution and
//! navigation cues. Equation 49 in docs/matematica. Pure queries over known virtual
//! geometry; no sensor noise, hardware driver or measured calibration.
use crate::{
    Config, Error, Result,
    math::Vec3,
    physics::ballistics::{Ballistics, Body, Wall},
    scene::{self, RangeHit, Surface},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HandheldConfig {
    /// The desktop places the emitter at the hand and sends `Command::Aim`.
    pub enabled: bool,
    /// Muzzle offset from the eyes in the view frame: x right, y up, z forward, metres.
    pub grip_offset_m: Vec3,
    /// Solve elevation/azimuth so the jet lands on the sighted point of the target wall.
    pub auto_correction: bool,
    pub max_correction_degrees: f64,
    /// With the network enabled, move the desired impact vertically to the exit centre
    /// height, so both mouths share the floor and a standing body can pass and return.
    pub level_with_exit: bool,
    /// Accepted residual miss of the solution in the wall plane, metres.
    pub tolerance_m: f64,
    pub rangefinder_max_m: f64,
    /// Square multi-zone ToF grid: zones per side and full field of view.
    pub scan_zones: u32,
    pub scan_fov_degrees: f64,
    /// Device display edge, pixels (square).
    pub display_px: u32,
}
impl Default for HandheldConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            grip_offset_m: Vec3::new(0.10, -0.14, 0.62),
            auto_correction: true,
            max_correction_degrees: 20.0,
            level_with_exit: true,
            tolerance_m: 0.002,
            rangefinder_max_m: 40.0,
            scan_zones: 4,
            scan_fov_degrees: 12.0,
            display_px: 300,
        }
    }
}
impl HandheldConfig {
    pub fn validate(&self) -> Result<()> {
        let ok = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if !self.grip_offset_m.is_finite()
            || self.grip_offset_m.length() > 1.5
            || !ok(self.max_correction_degrees, 0.0, 45.0)
            || !ok(self.tolerance_m, 1e-5, 0.5)
            || !ok(self.rangefinder_max_m, 0.1, 1e4)
            || !(1..=8).contains(&self.scan_zones)
            || !ok(self.scan_fov_degrees, 0.0, 60.0)
            || !(120..=600).contains(&self.display_px)
        {
            return Err(Error("invalid handheld parameters".into()));
        }
        Ok(())
    }
}

/// Where the device is and where it points. `sight` is the rangefinder/eye line;
/// the barrel direction actually launched is stored in `world.aim`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevicePose {
    pub emitter_m: Vec3,
    pub sight: Vec3,
}
/// Muzzle pose for an eye pose, using the configured grip offset. The sight converges on
/// the solid point under the screen crosshair (no parallax); without one it is parallel.
pub fn grip_pose(c: &Config, eye_m: Vec3, forward: Vec3, up: Vec3) -> Option<DevicePose> {
    let forward = forward.normalized()?;
    // Same view basis as the player camera and the GPU: right = up × forward.
    let right = up.cross(forward).normalized()?;
    let up = forward.cross(right);
    let g = c.handheld.grip_offset_m;
    let emitter_m = eye_m + right * g.x + up * g.y + forward * g.z;
    let sight = scene::range(c, eye_m, forward)
        .filter(|hit| hit.distance_m <= c.handheld.rangefinder_max_m)
        .map(|hit| hit.position_m - emitter_m)
        .filter(|d| d.dot(forward) > 0.05)
        .and_then(Vec3::normalized)
        .unwrap_or(forward);
    Some(DevicePose { emitter_m, sight })
}
/// Rejects a pose that the static configuration would also reject.
pub fn validate_pose(c: &Config, pose: DevicePose) -> Result<()> {
    let w = &c.world;
    let n = w.wall_normal.normalized().expect("validated wall normal");
    if !pose.emitter_m.is_finite()
        || pose.emitter_m.length() > 1e6
        || pose.sight.normalized().is_none()
        || pose.emitter_m.y <= w.ground_y_m
        || (pose.emitter_m - w.wall_center_m).dot(n).abs() <= 1e-6
    {
        return Err(Error(
            "device pose must be finite, above ground and off the wall plane".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanZone {
    pub row: u32,
    pub column: u32,
    pub hit: Option<RangeHit>,
}
#[derive(Debug, Clone, Serialize)]
pub struct SurfaceScan {
    pub zones: Vec<ScanZone>,
    pub nearest_m: Option<f64>,
    /// Every zone sees the target wall: the sighted patch is one known plane.
    pub uniform_target_wall: bool,
    /// The aperture ellipse fits on the sighted face around the desired impact.
    pub portal_fits: bool,
    /// It fits only after sliding along the face (`portal.slide_to_fit`).
    pub portal_adjusted: bool,
    /// The body fits that aperture: standing in front of an upright mouth, or dropping
    /// into one in the floor (player capsule rule).
    pub body_fits: bool,
}
/// n×n zones over the field of view, like a multi-zone ToF sensor; beyond max range is None.
pub fn scan(c: &Config, pose: DevicePose, destination: usize) -> SurfaceScan {
    let h = &c.handheld;
    let sight = pose.sight.normalized().unwrap_or(Vec3::Z);
    let helper = if sight.y.abs() < 0.95 {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let right = helper
        .cross(sight)
        .normalized()
        .expect("nonparallel helper");
    let up = sight.cross(right);
    let n = h.scan_zones;
    let half = (h.scan_fov_degrees.to_radians() * 0.5).tan();
    let mut zones = Vec::with_capacity((n * n) as usize);
    for row in 0..n {
        for column in 0..n {
            let u = (f64::from(column) + 0.5) / f64::from(n) * 2.0 - 1.0;
            let v = 1.0 - (f64::from(row) + 0.5) / f64::from(n) * 2.0;
            let direction = sight + right * (u * half) + up * (v * half);
            let hit = scene::range(c, pose.emitter_m, direction)
                .filter(|hit| hit.distance_m <= h.rangefinder_max_m);
            zones.push(ScanZone { row, column, hit });
        }
    }
    let nearest_m = zones
        .iter()
        .filter_map(|z| z.hit.as_ref().map(|hit| hit.distance_m))
        .min_by(f64::total_cmp);
    let uniform_target_wall = zones.iter().all(|z| {
        z.hit
            .as_ref()
            .is_some_and(|hit| hit.surface == Surface::TargetWall)
    });
    let target = desired_target(c, pose, destination);
    let opening = target
        .as_ref()
        .and_then(|(hit, t, _)| crate::opening::opening(c, hit.surface, *t, pose.sight));
    let portal_fits = opening.is_some();
    let portal_adjusted = target
        .as_ref()
        .zip(opening)
        .is_some_and(|((_, t, _), o)| (*t - o.center_m).length() > 1e-9);
    let body_fits = opening.is_some_and(|o| {
        // Standing in front of an upright mouth, or dropping into one in the floor.
        let feet = if o.normal.y.abs() < 0.5 {
            Vec3::new(o.center_m.x, c.world.ground_y_m, o.center_m.z)
        } else {
            o.center_m
        };
        crate::player::body_fits(c, o.mouth(), feet, c.player.height_m)
    });
    SurfaceScan {
        zones,
        nearest_m,
        uniform_target_wall,
        portal_fits,
        portal_adjusted,
        body_fits,
    }
}
/// Sighted reading on a face that accepts an opening and the desired impact derived from
/// it, with a flag for exit levelling (target wall only). None if the sight does not rest
/// on such a face within range.
pub fn desired_target(
    c: &Config,
    pose: DevicePose,
    destination: usize,
) -> Option<(RangeHit, Vec3, bool)> {
    let hit = sighted(c, pose).filter(|hit| crate::opening::accepts(c, hit.surface))?;
    let wall = Wall::from_config(c);
    if hit.surface == Surface::TargetWall
        && c.handheld.level_with_exit
        && c.network.enabled
        && destination < c.network.destinations.len()
        && wall.up.y > 0.9
    {
        let exit = crate::network::exit(c, destination).center_m;
        // Slide along the wall's up axis until the centre height matches the exit's.
        let target = hit.position_m + wall.up * ((exit.y - hit.position_m.y) / wall.up.y);
        return Some((hit, target, true));
    }
    let target = hit.position_m;
    Some((hit, target, false))
}
/// Central rangefinder reading along the sight line, limited to the configured range.
pub fn sighted(c: &Config, pose: DevicePose) -> Option<RangeHit> {
    scene::range(c, pose.emitter_m, pose.sight)
        .filter(|hit| hit.distance_m <= c.handheld.rangefinder_max_m)
}

#[derive(Debug, Clone, Serialize)]
pub struct FireSolution {
    /// Desired impact: the sighted point, or its exit-levelled counterpart.
    pub target_m: Vec3,
    pub sighted_m: Vec3,
    pub levelled: bool,
    pub range_m: f64,
    pub launch_direction: Vec3,
    pub elevation_rad: f64,
    pub azimuth_rad: f64,
    pub flight_s: f64,
    pub impact_m: Vec3,
    /// Residual distance between predicted impact and target in the wall plane.
    pub miss_m: f64,
    pub converged: bool,
    pub iterations: u32,
}
/// Launch direction rotated by elevation (about the horizontal axis normal to the
/// sight) and then by azimuth (about +Y). None for a near-vertical sight.
pub fn rotate_sight(sight: Vec3, elevation_rad: f64, azimuth_rad: f64) -> Option<Vec3> {
    let s = sight.normalized()?;
    let lift = (Vec3::Y - s * s.y).normalized()?;
    let d = s * elevation_rad.cos() + lift * elevation_rad.sin();
    let (sin, cos) = azimuth_rad.sin_cos();
    Some(Vec3::new(
        d.x * cos + d.z * sin,
        d.y,
        -d.x * sin + d.z * cos,
    ))
}
/// First crossing of the infinite plane of the sighted face, ignoring other solids. The
/// verifying prediction (`firing::assess`) still reports the real first contact.
fn plane_impact(
    c: &Config,
    model: &Ballistics,
    plane: &crate::network::Mouth,
    origin: Vec3,
    direction: Vec3,
    speed: f64,
    launch_s: f64,
) -> Option<(f64, Vec3)> {
    let mut body = Body {
        position: origin,
        velocity: direction * speed,
    };
    let mut time = 0.0;
    while time < c.simulation.max_flight_s {
        let h = c.simulation.step_s.min(c.simulation.max_flight_s - time);
        if !model.step_is_resolved(body, h) {
            return None;
        }
        if let Some((dt, hit)) =
            model.crossing_at(body, h, plane.center_m, plane.normal, launch_s + time)
        {
            return Some((time + dt, hit.position));
        }
        body = model.advance_at(body, h, launch_s + time);
        time += h;
        if !body.position.is_finite() {
            return None;
        }
    }
    None
}
/// Newton iteration with a finite-difference Jacobian over (elevation, azimuth), so the
/// predicted plane impact meets the sighted point. Returns None if the sight does not
/// rest on the target wall or no impact exists.
pub fn solve(
    c: &Config,
    pose: DevicePose,
    destination: usize,
    launch_s: f64,
) -> Option<FireSolution> {
    let (hit, target, levelled) = desired_target(c, pose, destination)?;
    let model = Ballistics::from_config(c);
    let (normal, up) = crate::opening::frame(c, hit.surface, hit.position_m, pose.sight)?;
    let plane = crate::network::Mouth::new(target, normal, up);
    let speed = c.fluid.muzzle_speed_m_s;
    let limit = c.handheld.max_correction_degrees.to_radians();
    let error = |x: [f64; 2]| -> Option<([f64; 2], f64, Vec3, Vec3)> {
        let d = rotate_sight(pose.sight, x[0], x[1])?;
        let (t, p) = plane_impact(c, &model, &plane, pose.emitter_m, d, speed, launch_s)?;
        let miss = p - target;
        Some(([miss.dot(plane.right), miss.dot(plane.up)], t, p, d))
    };
    // Initial elevation: the angle to the target plus the drag-free drop g t²/2.
    let to_target = target - pose.emitter_m;
    let range = to_target.length();
    let t0 = range / speed;
    let sight = pose.sight.normalized()?;
    let offset = (to_target.y / range).asin() - sight.y.asin();
    let mut x = [
        (offset + (0.5 * c.earth.gravity_m_s2 * t0 * t0 / range).atan()).clamp(-limit, limit),
        0.0,
    ];
    let mut best = None;
    let mut iterations = 0;
    for _ in 0..12 {
        iterations += 1;
        let (e, t, p, d) = error(x)?;
        let miss = e[0].hypot(e[1]);
        best = Some((x, t, p, d, miss));
        if miss <= c.handheld.tolerance_m {
            break;
        }
        let step = 1e-5;
        let (ex, ..) = error([x[0] + step, x[1]])?;
        let (ey, ..) = error([x[0], x[1] + step])?;
        // Columns: d(error)/d(elevation), d(error)/d(azimuth).
        let j = [
            [(ex[0] - e[0]) / step, (ey[0] - e[0]) / step],
            [(ex[1] - e[1]) / step, (ey[1] - e[1]) / step],
        ];
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if !det.is_finite() || det.abs() < 1e-12 {
            break;
        }
        let dx = [
            (j[1][1] * e[0] - j[0][1] * e[1]) / det,
            (-j[1][0] * e[0] + j[0][0] * e[1]) / det,
        ];
        x = [
            (x[0] - dx[0]).clamp(-limit, limit),
            (x[1] - dx[1]).clamp(-limit, limit),
        ];
    }
    let (x, flight_s, impact_m, launch_direction, miss_m) = best?;
    Some(FireSolution {
        target_m: target,
        sighted_m: hit.position_m,
        levelled,
        range_m: hit.distance_m,
        launch_direction,
        elevation_rad: x[0],
        azimuth_rad: x[1],
        flight_s,
        impact_m,
        miss_m,
        converged: miss_m <= c.handheld.tolerance_m,
        iterations,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct NavigationCue {
    pub destination: usize,
    pub name: String,
    pub distance_m: f64,
    /// Horizontal angle from the sight to the exit anchor, +right, radians.
    pub bearing_rad: f64,
    pub height_difference_m: f64,
}
/// Direction to the selected exit anchor from the device. Requires network.enabled.
pub fn navigation(c: &Config, pose: DevicePose, destination: usize) -> Option<NavigationCue> {
    if !c.network.enabled || destination >= c.network.destinations.len() {
        return None;
    }
    let exit = crate::network::exit(c, destination);
    let delta = exit.center_m - pose.emitter_m;
    let heading = |v: Vec3| v.x.atan2(v.z);
    let flat = Vec3::new(delta.x, 0.0, delta.z);
    let bearing_rad = if flat.length() > 1e-9 && pose.sight.x.hypot(pose.sight.z) > 1e-9 {
        (heading(flat) - heading(pose.sight) + std::f64::consts::PI)
            .rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI
    } else {
        0.0
    };
    Some(NavigationCue {
        destination,
        name: c.network.destinations[destination].name.clone(),
        distance_m: delta.length(),
        // Heading is atan2(x,z); with +X right of +Z, a positive difference is to the right.
        bearing_rad,
        height_difference_m: delta.y,
    })
}
