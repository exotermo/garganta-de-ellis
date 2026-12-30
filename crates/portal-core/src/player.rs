//! Deterministic, upright kinematic human proxy. Not a biomechanical model.
//! Capsule contacts use bounded substeps; aperture clearance uses a conservative
//! rectangle enclosing its projection. Only stable, upright pairs are traversable.
use crate::{Config, Error, Result, Snapshot, domain::PortalView, math::Vec3, network::Mouth};
use serde::{Deserialize, Serialize};

const SKIN: f64 = 0.002;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PlayerConfig {
    pub enabled: bool,
    pub spawn_feet_m: Vec3,
    pub yaw_degrees: f64,
    pub height_m: f64,
    pub radius_m: f64,
    pub eye_height_m: f64,
    pub crouch_height_m: f64,
    pub crouch_eye_height_m: f64,
    pub mass_kg: f64,
    pub walk_speed_m_s: f64,
    pub run_speed_m_s: f64,
    pub acceleration_m_s2: f64,
    pub air_acceleration_m_s2: f64,
    pub jump_speed_m_s: f64,
    pub mouse_sensitivity_rad: f64,
}
impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            spawn_feet_m: Vec3::new(0.0, 0.0, -0.7),
            yaw_degrees: 0.0,
            height_m: 1.75,
            radius_m: 0.22,
            eye_height_m: 1.62,
            crouch_height_m: 1.05,
            crouch_eye_height_m: 0.94,
            mass_kg: 75.0,
            walk_speed_m_s: 1.5,
            run_speed_m_s: 3.0,
            acceleration_m_s2: 10.0,
            air_acceleration_m_s2: 2.0,
            jump_speed_m_s: 3.5,
            mouse_sensitivity_rad: 0.0025,
        }
    }
}
impl PlayerConfig {
    pub fn validate(&self) -> Result<()> {
        for (name, value, lo, hi) in [
            ("height_m", self.height_m, 0.8, 2.5),
            ("radius_m", self.radius_m, 0.1, 0.5),
            ("eye_height_m", self.eye_height_m, 0.1, self.height_m),
            (
                "crouch_height_m",
                self.crouch_height_m,
                2.0 * self.radius_m,
                self.height_m,
            ),
            (
                "crouch_eye_height_m",
                self.crouch_eye_height_m,
                0.1,
                self.crouch_height_m,
            ),
            ("mass_kg", self.mass_kg, 20.0, 300.0),
            ("walk_speed_m_s", self.walk_speed_m_s, 0.1, 6.0),
            (
                "run_speed_m_s",
                self.run_speed_m_s,
                self.walk_speed_m_s,
                12.0,
            ),
            ("acceleration_m_s2", self.acceleration_m_s2, 0.1, 50.0),
            (
                "air_acceleration_m_s2",
                self.air_acceleration_m_s2,
                0.0,
                20.0,
            ),
            ("jump_speed_m_s", self.jump_speed_m_s, 0.0, 10.0),
            (
                "mouse_sensitivity_rad",
                self.mouse_sensitivity_rad,
                0.0001,
                0.02,
            ),
            ("yaw_degrees", self.yaw_degrees, -360.0, 360.0),
        ] {
            if !value.is_finite() || !(lo..=hi).contains(&value) {
                return Err(Error(format!("invalid player.{name}")));
            }
        }
        if !self.spawn_feet_m.is_finite()
            || self.spawn_feet_m.length() > 1e6
            || self.height_m < 2.0 * self.radius_m
        {
            return Err(Error("invalid player spawn or capsule dimensions".into()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct MovementInput {
    pub forward: f64,
    pub right: f64,
    pub run: bool,
    pub crouch: bool,
    /// Rising edge, not a held key. Desktop latches it until a physics tick.
    pub jump: bool,
}
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ViewPose {
    pub position_m: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementBlock {
    Solid,
    PortalInactive,
    BackFace,
    BodyDoesNotFit,
    ExitBlocked,
    UnsupportedOrientation,
    OverlappingMouths,
    /// Leaving through a mouth in the floor needs `v²/(2g) ≥ body height` to climb out.
    TooSlowToRise,
}
#[derive(Debug, Clone, Serialize)]
pub struct Traversal {
    pub tick: u64,
    pub pair_id: u64,
    pub from_exit: bool,
    pub source_feet_m: Vec3,
    pub destination_feet_m: Vec3,
    pub velocity_before_m_s: Vec3,
    pub velocity_after_m_s: Vec3,
    pub kinetic_energy_j: f64,
}
#[derive(Debug, Clone, Serialize)]
pub struct Player {
    pub feet_m: Vec3,
    pub velocity_m_s: Vec3,
    pub forward: Vec3,
    pub grounded: bool,
    pub crouched: bool,
    pub traversals: u64,
    pub blocked: Option<MovementBlock>,
}

impl Player {
    /// Requires a validated configuration. A bad spawn is reported, not teleported.
    pub fn new(c: &Config) -> Result<Self> {
        c.player.validate()?;
        let yaw = c.player.yaw_degrees.to_radians();
        let player = Self {
            feet_m: c.player.spawn_feet_m,
            velocity_m_s: Vec3::ZERO,
            forward: Vec3::new(yaw.sin(), 0.0, yaw.cos()),
            grounded: false,
            crouched: false,
            traversals: 0,
            blocked: None,
        };
        if static_blocked(c, None, player.feet_m, c.player.height_m)
            || planes(c, None)
                .iter()
                .any(|p| p.overlaps(player.feet_m, c.player.height_m, c.player.radius_m))
        {
            return Err(Error(
                "player spawn intersects ground, obstacle or anchor wall".into(),
            ));
        }
        Ok(player)
    }
    pub fn height(&self, c: &Config) -> f64 {
        if self.crouched {
            c.player.crouch_height_m
        } else {
            c.player.height_m
        }
    }
    pub fn camera(&self, c: &Config) -> ViewPose {
        ViewPose {
            position_m: self.feet_m
                + Vec3::Y
                    * if self.crouched {
                        c.player.crouch_eye_height_m
                    } else {
                        c.player.eye_height_m
                    },
            forward: self.forward,
            up: Vec3::Y,
        }
    }
    pub fn look(&mut self, yaw_rad: f64, pitch_rad: f64) {
        if !yaw_rad.is_finite() || !pitch_rad.is_finite() {
            return;
        }
        let yaw =
            (self.forward.x.atan2(self.forward.z) + yaw_rad).rem_euclid(std::f64::consts::TAU);
        let pitch = (self.forward.y.clamp(-1.0, 1.0).asin() + pitch_rad).clamp(-1.5, 1.5);
        self.forward = Vec3::new(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
    }
    /// Advance once per device physics tick; movement never modifies its energy ledger.
    pub fn step(
        &mut self,
        c: &Config,
        s: &Snapshot,
        input: MovementInput,
        dt: f64,
    ) -> Result<Vec<Traversal>> {
        if !dt.is_finite()
            || !(0.0..=0.05).contains(&dt)
            || !input.forward.is_finite()
            || !input.right.is_finite()
            || !self.feet_m.is_finite()
            || !self.velocity_m_s.is_finite()
            || self.velocity_m_s.length() > 100.0
            || !self.forward.is_finite()
            || (self.forward.length() - 1.0).abs() > 1e-6
        {
            return Err(Error("invalid player state, input or timestep".into()));
        }
        if !c.player.enabled || dt == 0.0 {
            return Ok(vec![]);
        }
        self.blocked = None;
        if input.crouch {
            self.crouched = true;
        } else if self.crouched
            && !Self::collides(
                c,
                s,
                self.feet_m,
                self.feet_m,
                c.player.height_m,
                self.velocity_m_s,
            )
            .0
        {
            self.crouched = false;
        }
        let height = self.height(c);
        // If a portal closes while the body straddles the plane, push it to a
        // free side. This is a gameplay recovery policy, not matter compression.
        for plane in planes(c, Some(s)) {
            if plane.overlaps(self.feet_m, height, c.player.radius_m)
                && plane.side().is_none_or(|exit| {
                    plane.candidates.iter().all(|&i| {
                        Self::gate(
                            c,
                            s,
                            &s.portals[i],
                            exit,
                            self.feet_m,
                            self.feet_m,
                            height,
                            self.velocity_m_s,
                        )
                        .is_err()
                    })
                })
            {
                let center = self.feet_m + Vec3::Y * (height * 0.5);
                let d = (center - plane.mouth.center_m).dot(plane.mouth.normal);
                let reach = c.player.radius_m
                    + (height * 0.5 - c.player.radius_m) * plane.mouth.normal.y.abs()
                    + SKIN;
                for side in [
                    if d < 0.0 { -1.0 } else { 1.0 },
                    if d < 0.0 { 1.0 } else { -1.0 },
                ] {
                    let next = self.feet_m + plane.mouth.normal * (side * (reach + SKIN) - d);
                    if !Self::collides(c, s, self.feet_m, next, height, self.velocity_m_s).0 {
                        self.feet_m = next;
                        let vn = self.velocity_m_s.dot(plane.mouth.normal);
                        self.velocity_m_s = self.velocity_m_s - plane.mouth.normal * vn;
                        break;
                    }
                }
            }
        }
        self.grounded = static_blocked(c, Some(s), self.feet_m - Vec3::Y * SKIN, height);
        let flat = Vec3::new(self.forward.x, 0.0, self.forward.z)
            .normalized()
            .unwrap_or(Vec3::Z);
        let right = Vec3::Y.cross(flat);
        let mut wish = flat * input.forward.clamp(-1.0, 1.0) + right * input.right.clamp(-1.0, 1.0);
        if wish.length() > 1.0 {
            wish = wish.normalized().unwrap();
        }
        let speed = if self.crouched {
            c.player.walk_speed_m_s * 0.5
        } else if input.run {
            c.player.run_speed_m_s
        } else {
            c.player.walk_speed_m_s
        };
        let horizontal = Vec3::new(self.velocity_m_s.x, 0.0, self.velocity_m_s.z);
        let change = wish * speed - horizontal;
        let acceleration = if self.grounded {
            c.player.acceleration_m_s2
        } else {
            c.player.air_acceleration_m_s2
        };
        let change = change * (acceleration * dt / change.length().max(1e-12)).min(1.0);
        self.velocity_m_s += change;
        if input.jump && self.grounded && !self.crouched {
            self.velocity_m_s.y = c.player.jump_speed_m_s;
            self.grounded = false;
        }
        self.velocity_m_s.y = if self.grounded && self.velocity_m_s.y <= 0.0 {
            0.0
        } else {
            (self.velocity_m_s.y - c.earth.gravity_m_s2 * dt).max(-30.0)
        };
        let count =
            ((self.velocity_m_s.length() * dt / (c.player.radius_m * 0.2)).ceil() as u32).max(1);
        let mut events = vec![];
        for _ in 0..count {
            let delta = self.velocity_m_s * (dt / f64::from(count));
            if !self.try_move(c, s, delta, &mut events) {
                // Slide along contacts; rejected components lose velocity.
                for axis in [0, 2, 1] {
                    let movement = match axis {
                        0 => Vec3::new(delta.x, 0.0, 0.0),
                        1 => Vec3::new(0.0, delta.y, 0.0),
                        _ => Vec3::new(0.0, 0.0, delta.z),
                    };
                    if movement.length() < 1e-14 {
                        continue;
                    }
                    let before = events.len();
                    if !self.try_move(c, s, movement, &mut events) {
                        match axis {
                            0 => self.velocity_m_s.x = 0.0,
                            1 => {
                                self.velocity_m_s.y = 0.0;
                                if delta.y < 0.0 {
                                    self.grounded = true;
                                }
                            }
                            _ => self.velocity_m_s.z = 0.0,
                        }
                    }
                    // A rotated crossing invalidates the remaining old-frame components.
                    if events.len() != before {
                        break;
                    }
                }
            }
        }
        Ok(events)
    }
    #[allow(clippy::too_many_arguments)]
    fn gate(
        c: &Config,
        s: &Snapshot,
        view: &PortalView,
        from_exit: bool,
        approach_feet: Vec3,
        feet: Vec3,
        height: f64,
        velocity: Vec3,
    ) -> std::result::Result<(), MovementBlock> {
        let pair = view.pair.as_ref().ok_or(MovementBlock::PortalInactive)?;
        if !view.passable() {
            return Err(MovementBlock::PortalInactive);
        }
        let (a, b) = if from_exit {
            (pair.exit, pair.entry)
        } else {
            (pair.entry, pair.exit)
        };
        // Upright mouths and mouths in a horizontal floor; tilted planes are not modelled.
        let supported = |m: Mouth| {
            m.up.dot(Vec3::Y) >= 1.0 - 1e-6
                || (floor_mouth(m) && (m.center_m.y - c.world.ground_y_m).abs() < 1e-6)
        };
        if !supported(a) || !supported(b) {
            return Err(MovementBlock::UnsupportedOrientation);
        }
        if (a.center_m - b.center_m).length() < 4.0 * c.player.radius_m {
            return Err(MovementBlock::OverlappingMouths);
        }
        // A floor exit is a climb: a body moving into `a` must clear its own height,
        // v²/(2g) ≥ h. One already leaving (or at rest) cannot cross, so it is not tested.
        let into = -velocity.dot(a.normal);
        if floor_mouth(b) && into > 0.0 && into * into < 2.0 * c.earth.gravity_m_s2 * height {
            return Err(MovementBlock::TooSlowToRise);
        }
        // Only the front half-space connects. Use the position before the
        // proposed move, so a front approach can reach and cross the plane.
        let approach_center = approach_feet + Vec3::Y * (height * 0.5);
        if (approach_center - a.center_m).dot(a.normal) <= 0.0 {
            return Err(MovementBlock::BackFace);
        }
        let center = feet + Vec3::Y * (height * 0.5);
        let projected = feet - a.normal * (center - a.center_m).dot(a.normal);
        let mapped = map_body(c, a, b, projected, height);
        if !body_fits(c, a, projected, height) || !body_fits(c, b, mapped, height) {
            return Err(MovementBlock::BodyDoesNotFit);
        }
        if static_blocked(c, Some(s), mapped, height)
            || static_blocked(
                c,
                Some(s),
                mapped + b.normal * (c.player.radius_m + SKIN),
                height,
            )
        {
            return Err(MovementBlock::ExitBlocked);
        }
        Ok(())
    }
    fn collides(
        c: &Config,
        s: &Snapshot,
        approach_feet: Vec3,
        feet: Vec3,
        height: f64,
        velocity: Vec3,
    ) -> (bool, Option<MovementBlock>) {
        if static_blocked(c, Some(s), feet, height) {
            return (true, Some(MovementBlock::Solid));
        }
        let center = feet + Vec3::Y * (height * 0.5);
        for plane in planes(c, Some(s)) {
            if !plane.overlaps(feet, height, c.player.radius_m) {
                continue;
            }
            let Some(exit) = plane.side() else {
                return (true, Some(MovementBlock::Solid));
            };
            // Any open portal whose mouth lies on this plane may let the body through;
            // when none does, report the reason of the nearest one.
            let mut nearest: Option<(f64, MovementBlock)> = None;
            let mut passed = plane.candidates.is_empty().then_some(false);
            for &i in &plane.candidates {
                let view = &s.portals[i];
                let mouth = view.pair.map(|p| if exit { p.exit } else { p.entry });
                match Self::gate(c, s, view, exit, approach_feet, feet, height, velocity) {
                    Ok(()) => {
                        passed = Some(true);
                        break;
                    }
                    Err(reason) => {
                        let d = mouth.map_or(f64::INFINITY, |m| (center - m.center_m).length());
                        if nearest.is_none_or(|(best, _)| d < best) {
                            nearest = Some((d, reason));
                        }
                    }
                }
            }
            if passed != Some(true) {
                let reason = nearest.map_or(MovementBlock::PortalInactive, |(_, r)| r);
                return (true, Some(reason));
            }
        }
        (false, None)
    }
    fn try_move(
        &mut self,
        c: &Config,
        s: &Snapshot,
        delta: Vec3,
        events: &mut Vec<Traversal>,
    ) -> bool {
        let end = self.feet_m + delta;
        let height = self.height(c);
        let (blocked, reason) = Self::collides(c, s, self.feet_m, end, height, self.velocity_m_s);
        if blocked {
            if delta.y.abs() < 1e-12 && delta.x.abs() + delta.z.abs() > 1e-12 {
                self.blocked = reason;
            }
            return false;
        }
        {
            // Earliest crossing over every open pair; on a tie (several pairs share the
            // exit) the newest portal wins.
            let mut crossing: Option<(f64, bool, Mouth, Mouth, usize)> = None;
            let mouths = s.portals.iter().enumerate().filter_map(|(i, v)| {
                v.pair
                    .map(|p| [(false, p.entry, p.exit, i), (true, p.exit, p.entry, i)])
            });
            for (from_exit, a, b, index) in mouths.flatten() {
                let d0 = (self.feet_m + Vec3::Y * (height * 0.5) - a.center_m).dot(a.normal);
                let d1 = (end + Vec3::Y * (height * 0.5) - a.center_m).dot(a.normal);
                if d0 > 1e-10 && d1 <= 0.0 {
                    let t = d0 / (d0 - d1);
                    let feet = self.feet_m.lerp(end, t);
                    // Crossing the infinite plane outside its finite anchor is ordinary walking.
                    if !body_fits(c, a, feet, height) {
                        continue;
                    }
                    if crossing.is_none_or(|hit| t <= hit.0) {
                        crossing = Some((t, from_exit, a, b, index));
                    }
                }
            }
            if let Some((t, from_exit, a, b, index)) = crossing {
                let view = &s.portals[index];
                let pair_id = view.id;
                let at_plane = self.feet_m.lerp(end, t);
                if let Err(reason) = Self::gate(
                    c,
                    s,
                    view,
                    from_exit,
                    self.feet_m,
                    at_plane,
                    height,
                    self.velocity_m_s,
                ) {
                    self.blocked = Some(reason);
                    return false;
                }
                let before = self.velocity_m_s;
                let after = a.map_direction(b, before);
                let mapped = map_body(c, a, b, end, height) + b.normal * SKIN;
                // Validate egress in its own frame. The old source position
                // can lie behind the destination wall even on a valid crossing.
                if Self::collides(c, s, mapped, mapped, height, after).0 || events.len() >= 8 {
                    self.blocked = Some(MovementBlock::ExitBlocked);
                    return false;
                }
                self.feet_m = mapped;
                self.velocity_m_s = after;
                let turned = a.map_direction(b, self.forward);
                let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalized();
                // The body stays upright; through a floor mouth it faces its new motion.
                self.forward = if floor_mouth(a) || floor_mouth(b) {
                    flat(after)
                        .or(flat(b.normal))
                        .or(flat(self.forward))
                        .unwrap_or(Vec3::Z)
                } else {
                    turned.normalized().unwrap()
                };
                self.traversals += 1;
                events.push(Traversal {
                    tick: s.tick,
                    pair_id,
                    from_exit,
                    source_feet_m: at_plane,
                    destination_feet_m: map_body(c, a, b, at_plane, height),
                    velocity_before_m_s: before,
                    velocity_after_m_s: self.velocity_m_s,
                    kinetic_energy_j: 0.5 * c.player.mass_kg * before.dot(before),
                });
                return true;
            }
        }
        self.feet_m = end;
        true
    }
}

/// Conservative containment: every corner of the projected capsule's bounding
/// rectangle must fit the ellipse. This can reject some valid near-rim poses.
pub fn body_fits(c: &Config, mouth: Mouth, feet: Vec3, height: f64) -> bool {
    let radius = c.player.radius_m + SKIN;
    let center = feet + Vec3::Y * (height * 0.5) - mouth.center_m;
    let segment_half = height * 0.5 - c.player.radius_m;
    let rx = radius + segment_half * mouth.right.y.abs();
    let ry = radius + segment_half * mouth.up.y.abs();
    let x = center.dot(mouth.right).abs() + rx;
    let y = center.dot(mouth.up).abs() + ry;
    (x / (c.portal.width_m * 0.5)).powi(2) + (y / (c.portal.height_m * 0.5)).powi(2) <= 1.0
}

/// A mouth lying in a horizontal floor, opening upward.
fn floor_mouth(m: Mouth) -> bool {
    m.normal.y >= 1.0 - 1e-6
}
/// Where an upright body lands after the rigid mouth map: its center is mapped and it
/// stays upright. Leaving a floor mouth through an upright one, it stands on the ground.
fn map_body(c: &Config, a: Mouth, b: Mouth, feet: Vec3, height: f64) -> Vec3 {
    let half = Vec3::Y * (height * 0.5);
    let mut out = a.map_point(b, feet + half) - half;
    if floor_mouth(a) && !floor_mouth(b) {
        out.y = out.y.max(c.world.ground_y_m);
    }
    out
}
/// Whether an open, stable mouth in the floor lets this body through the ground.
fn floor_open(c: &Config, s: &Snapshot, feet: Vec3, height: f64) -> bool {
    s.portals.iter().filter(|v| v.passable()).any(|v| {
        v.pair.is_some_and(|pair| {
            [pair.entry, pair.exit].into_iter().any(|m| {
                floor_mouth(m)
                    && (m.center_m.y - c.world.ground_y_m).abs() < 1e-6
                    && body_fits(c, m, feet, height)
            })
        })
    })
}
/// Exact overlap of an upright capsule and configured AABBs; floor is a halfspace,
/// open where a stable floor mouth holds the body's footprint.
fn static_blocked(c: &Config, s: Option<&Snapshot>, feet: Vec3, height: f64) -> bool {
    if feet.y < c.world.ground_y_m - 1e-8 && !s.is_some_and(|s| floor_open(c, s, feet, height)) {
        return true;
    }
    let radius = c.player.radius_m;
    c.world.obstacles.iter().any(|b| {
        let dx = (b.min_m.x - feet.x).max(0.0).max(feet.x - b.max_m.x);
        let dz = (b.min_m.z - feet.z).max(0.0).max(feet.z - b.max_m.z);
        let dy = (b.min_m.y - (feet.y + height - radius))
            .max(0.0)
            .max(feet.y + radius - b.max_m.y);
        dx * dx + dy * dy + dz * dz < radius * radius - 1e-10
    })
}
#[derive(Clone, Copy, PartialEq)]
enum Role {
    /// The anchor wall without the entry mouth on it: plain solid.
    Solid,
    Entry,
    Exit,
}
struct Plane {
    mouth: Mouth,
    width: f64,
    height: f64,
    role: Role,
    /// Indices in `Snapshot::portals` of the pairs with a mouth on this plane.
    candidates: Vec<usize>,
}
impl Plane {
    /// None for a solid plane, else whether it is the exit side.
    fn side(&self) -> Option<bool> {
        match self.role {
            Role::Solid => None,
            Role::Entry => Some(false),
            Role::Exit => Some(true),
        }
    }
    fn overlaps(&self, feet: Vec3, height: f64, radius: f64) -> bool {
        // A floor mouth only matters once the body is below the ground.
        if floor_mouth(self.mouth) && feet.y >= self.mouth.center_m.y - 1e-8 {
            return false;
        }
        let p = feet + Vec3::Y * (height * 0.5) - self.mouth.center_m;
        let segment = height * 0.5 - radius;
        let extent = |axis: Vec3| radius + segment * axis.y.abs() + SKIN;
        p.dot(self.mouth.normal).abs() < extent(self.mouth.normal)
            && p.dot(self.mouth.right).abs() < self.width * 0.5 + extent(self.mouth.right)
            && p.dot(self.mouth.up).abs() < self.height * 0.5 + extent(self.mouth.up)
    }
}
fn planes(c: &Config, s: Option<&Snapshot>) -> Vec<Plane> {
    let mut out = vec![];
    let views: &[PortalView] = s.map_or(&[], |s| &s.portals);
    let paired = || {
        views
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.pair.map(|p| (i, p)))
    };
    if c.world.wall_solid {
        let w = crate::physics::ballistics::Wall::from_config(c);
        let on_wall = |m: Mouth| {
            m.normal.dot(w.normal) > 1.0 - 1e-6
                && (m.center_m - w.center).dot(w.normal).abs() < 1e-6
        };
        let candidates: Vec<usize> = paired()
            .filter(|(_, p)| on_wall(p.entry))
            .map(|(i, _)| i)
            .collect();
        // With no portal the wall keeps the entry role (crossing reports inactive); with
        // portals only elsewhere it is a plain solid.
        let role = if candidates.is_empty() && paired().next().is_some() {
            Role::Solid
        } else {
            Role::Entry
        };
        out.push(Plane {
            mouth: Mouth::new(w.center, w.normal, w.up),
            width: w.width,
            height: w.height,
            role,
            candidates,
        });
    }
    for (i, p) in paired().filter(|(_, p)| floor_mouth(p.entry)) {
        out.push(Plane {
            mouth: p.entry,
            width: c.portal.width_m,
            height: c.portal.height_m,
            role: Role::Entry,
            candidates: vec![i],
        });
    }
    if c.network.enabled {
        let mut destinations: Vec<usize> = views.iter().map(|v| v.destination).collect();
        destinations.push(s.map_or(0, |s| s.destination));
        destinations.sort_unstable();
        destinations.dedup();
        for destination in destinations {
            let Some(d) = c.network.destinations.get(destination) else {
                continue;
            };
            out.push(Plane {
                mouth: crate::network::exit(c, destination),
                width: d.clearance_width_m,
                height: d.clearance_height_m,
                role: Role::Exit,
                candidates: paired()
                    .filter(|(_, p)| p.destination == destination)
                    .map(|(i, _)| i)
                    .collect(),
            });
        }
    }
    out
}
