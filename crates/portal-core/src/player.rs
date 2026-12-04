//! Deterministic, upright kinematic human proxy. Not a biomechanical model.
//! Capsule contacts use bounded substeps; aperture clearance uses a conservative
//! rectangle enclosing its projection. Only stable, upright pairs are traversable.
use crate::{Config, Error, Result, Snapshot, State, math::Vec3, network::Mouth};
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
        if static_blocked(c, player.feet_m, c.player.height_m)
            || planes(c, 0)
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
            && !Self::collides(c, s, self.feet_m, self.feet_m, c.player.height_m).0
        {
            self.crouched = false;
        }
        let height = self.height(c);
        // If a portal closes while the body straddles the plane, push it to a
        // free side. This is a gameplay recovery policy, not matter compression.
        for plane in planes(c, s.destination) {
            if plane.overlaps(self.feet_m, height, c.player.radius_m)
                && Self::gate(c, s, plane.exit, self.feet_m, self.feet_m, height).is_err()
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
                    if !Self::collides(c, s, self.feet_m, next, height).0 {
                        self.feet_m = next;
                        let vn = self.velocity_m_s.dot(plane.mouth.normal);
                        self.velocity_m_s = self.velocity_m_s - plane.mouth.normal * vn;
                        break;
                    }
                }
            }
        }
        self.grounded = static_blocked(c, self.feet_m - Vec3::Y * SKIN, height);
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
    fn gate(
        c: &Config,
        s: &Snapshot,
        from_exit: bool,
        approach_feet: Vec3,
        feet: Vec3,
        height: f64,
    ) -> std::result::Result<(), MovementBlock> {
        let pair = s
            .portal_pair
            .as_ref()
            .ok_or(MovementBlock::PortalInactive)?;
        if s.state != State::Stable || pair.aperture < 1.0 - 1e-6 {
            return Err(MovementBlock::PortalInactive);
        }
        let (a, b) = if from_exit {
            (pair.exit, pair.entry)
        } else {
            (pair.entry, pair.exit)
        };
        if a.up.dot(Vec3::Y) < 1.0 - 1e-6 || b.up.dot(Vec3::Y) < 1.0 - 1e-6 {
            return Err(MovementBlock::UnsupportedOrientation);
        }
        if (a.center_m - b.center_m).length() < 4.0 * c.player.radius_m {
            return Err(MovementBlock::OverlappingMouths);
        }
        // Only the front half-space connects. Use the position before the
        // proposed move, so a front approach can reach and cross the plane.
        let approach_center = approach_feet + Vec3::Y * (height * 0.5);
        if (approach_center - a.center_m).dot(a.normal) <= 0.0 {
            return Err(MovementBlock::BackFace);
        }
        let center = feet + Vec3::Y * (height * 0.5);
        let projected = feet - a.normal * (center - a.center_m).dot(a.normal);
        let mapped = a.map_point(b, projected);
        if !body_fits(c, a, projected, height) || !body_fits(c, b, mapped, height) {
            return Err(MovementBlock::BodyDoesNotFit);
        }
        if static_blocked(c, mapped, height)
            || static_blocked(c, mapped + b.normal * (c.player.radius_m + SKIN), height)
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
    ) -> (bool, Option<MovementBlock>) {
        if static_blocked(c, feet, height) {
            return (true, Some(MovementBlock::Solid));
        }
        for plane in planes(c, s.destination) {
            if plane.overlaps(feet, height, c.player.radius_m)
                && let Err(reason) = Self::gate(c, s, plane.exit, approach_feet, feet, height)
            {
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
        let (blocked, reason) = Self::collides(c, s, self.feet_m, end, height);
        if blocked {
            if delta.y.abs() < 1e-12 && delta.x.abs() + delta.z.abs() > 1e-12 {
                self.blocked = reason;
            }
            return false;
        }
        if let Some(pair) = &s.portal_pair {
            let mut crossing: Option<(f64, bool, Mouth, Mouth)> = None;
            for (from_exit, a, b) in [
                (false, pair.entry, pair.exit),
                (true, pair.exit, pair.entry),
            ] {
                let d0 = (self.feet_m + Vec3::Y * (height * 0.5) - a.center_m).dot(a.normal);
                let d1 = (end + Vec3::Y * (height * 0.5) - a.center_m).dot(a.normal);
                if d0 > 1e-10 && d1 <= 0.0 {
                    let t = d0 / (d0 - d1);
                    let feet = self.feet_m.lerp(end, t);
                    // Crossing the infinite plane outside its finite anchor is ordinary walking.
                    if !body_fits(c, a, feet, height) {
                        continue;
                    }
                    if crossing.is_none_or(|hit| t < hit.0) {
                        crossing = Some((t, from_exit, a, b));
                    }
                }
            }
            if let Some((t, from_exit, a, b)) = crossing {
                let at_plane = self.feet_m.lerp(end, t);
                if let Err(reason) = Self::gate(c, s, from_exit, self.feet_m, at_plane, height) {
                    self.blocked = Some(reason);
                    return false;
                }
                let mapped = a.map_point(b, end) + b.normal * SKIN;
                // Validate egress in its own frame. The old source position
                // can lie behind the destination wall even on a valid crossing.
                if Self::collides(c, s, mapped, mapped, height).0 || events.len() >= 8 {
                    self.blocked = Some(MovementBlock::ExitBlocked);
                    return false;
                }
                let before = self.velocity_m_s;
                self.feet_m = mapped;
                self.velocity_m_s = a.map_direction(b, before);
                self.forward = a.map_direction(b, self.forward).normalized().unwrap();
                self.traversals += 1;
                events.push(Traversal {
                    tick: s.tick,
                    pair_id: pair.id,
                    from_exit,
                    source_feet_m: at_plane,
                    destination_feet_m: a.map_point(b, at_plane),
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

/// Exact overlap of an upright capsule and configured AABBs; floor is a halfspace.
fn static_blocked(c: &Config, feet: Vec3, height: f64) -> bool {
    if feet.y < c.world.ground_y_m - 1e-8 {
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
struct Plane {
    mouth: Mouth,
    width: f64,
    height: f64,
    exit: bool,
}
impl Plane {
    fn overlaps(&self, feet: Vec3, height: f64, radius: f64) -> bool {
        let p = feet + Vec3::Y * (height * 0.5) - self.mouth.center_m;
        let segment = height * 0.5 - radius;
        let extent = |axis: Vec3| radius + segment * axis.y.abs() + SKIN;
        p.dot(self.mouth.normal).abs() < extent(self.mouth.normal)
            && p.dot(self.mouth.right).abs() < self.width * 0.5 + extent(self.mouth.right)
            && p.dot(self.mouth.up).abs() < self.height * 0.5 + extent(self.mouth.up)
    }
}
fn planes(c: &Config, destination: usize) -> Vec<Plane> {
    let mut out = vec![];
    if c.world.wall_solid {
        let w = crate::physics::ballistics::Wall::from_config(c);
        out.push(Plane {
            mouth: Mouth::new(w.center, w.normal, w.up),
            width: w.width,
            height: w.height,
            exit: false,
        });
    }
    if c.network.enabled
        && let Some(d) = c.network.destinations.get(destination)
    {
        out.push(Plane {
            mouth: crate::network::exit(c, destination),
            width: d.clearance_width_m,
            height: d.clearance_height_m,
            exit: true,
        });
    }
    out
}
