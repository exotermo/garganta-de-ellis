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
                && !(plane.wall && face_open(c, s, self.feet_m, height, wall_face(c)).is_some())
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
        if let Some(drape) = view.impact.drape {
            // A molded mark is entered through the faces it wets (`drape_entry`); its
            // exit plane is gated by the way back onto the terrain.
            if !from_exit {
                return Ok(());
            }
            // Only a body moving into the exit can cross it back.
            if velocity.dot(pair.exit.normal) >= 0.0 {
                return Ok(());
            }
            let center = feet + Vec3::Y * (height * 0.5);
            let depth = (pair.exit.center_m - center).dot(pair.exit.normal).max(0.0);
            return drape_return(
                c,
                s,
                view,
                &drape,
                approach_feet,
                feet,
                height,
                velocity,
                depth,
            )
            .map(|_| ());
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
            // Against a molded mark that wets the face but not the whole body: too large.
            let reason = if partly_wet(c, s, feet, height) {
                MovementBlock::BodyDoesNotFit
            } else {
                MovementBlock::Solid
            };
            return (true, Some(reason));
        }
        let center = feet + Vec3::Y * (height * 0.5);
        for plane in planes(c, Some(s)) {
            if !plane.overlaps(feet, height, c.player.radius_m) {
                continue;
            }
            if plane.wall && face_open(c, s, feet, height, wall_face(c)).is_some() {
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
        // Earliest crossing over every open pair; on a tie (several pairs share the exit)
        // the newest portal wins.
        let center0 = self.feet_m + Vec3::Y * (height * 0.5);
        let center1 = end + Vec3::Y * (height * 0.5);
        let mut crossing: Option<(f64, Crossing)> = None;
        let mut consider = |t: f64, k: Crossing| {
            if crossing.as_ref().is_none_or(|(best, _)| t <= *best) {
                crossing = Some((t, k));
            }
        };
        for (index, v) in s.portals.iter().enumerate() {
            let Some(p) = v.pair else { continue };
            let draped = v.impact.drape.is_some();
            for (from_exit, a, b) in [(false, p.entry, p.exit), (true, p.exit, p.entry)] {
                // A molded mark is entered through its faces, below.
                if draped && !from_exit {
                    continue;
                }
                let d0 = (center0 - a.center_m).dot(a.normal);
                let d1 = (center1 - a.center_m).dot(a.normal);
                if d0 > 1e-10 && d1 <= 0.0 {
                    let t = d0 / (d0 - d1);
                    let feet = self.feet_m.lerp(end, t);
                    // Crossing the infinite plane outside its finite anchor is ordinary walking.
                    if !body_fits(c, a, feet, height) {
                        continue;
                    }
                    consider(
                        t,
                        Crossing::Plane {
                            index,
                            from_exit,
                            a,
                            b,
                        },
                    );
                }
            }
        }
        // Molded marks: the body's center crosses a wet face of the terrain.
        let mut faces = touched_faces(c, end, height);
        faces.extend(touched_faces(c, self.feet_m, height));
        for face in faces {
            let d0 = (center0 - face.point).dot(face.normal);
            let d1 = (center1 - face.point).dot(face.normal);
            if d0 > 1e-10 && d1 <= 0.0 {
                let t = d0 / (d0 - d1);
                let x = center0.lerp(center1, t);
                if let Some(index) =
                    face_open(c, s, self.feet_m.lerp(end, t), height, face).filter(|&i| {
                        let v = &s.portals[i];
                        v.impact
                            .drape
                            .is_some_and(|d| d.covers(c, x, face.normal, v.aperture))
                    })
                {
                    consider(t, Crossing::Face { index, face, x });
                }
            }
        }
        let Some((t, kind)) = crossing else {
            self.feet_m = end;
            return true;
        };
        let at_plane = self.feet_m.lerp(end, t);
        let before = self.velocity_m_s;
        let (index, from_exit) = match kind {
            Crossing::Plane {
                index, from_exit, ..
            } => (index, from_exit),
            Crossing::Face { index, .. } => (index, false),
        };
        let view = &s.portals[index];
        // Where the body lands, its new velocity, the frames for the gaze, and whether a
        // floor (or a horizontal face) took part.
        let passage = match kind {
            Crossing::Plane { a, b, .. } if view.impact.drape.is_none() => {
                if let Err(reason) =
                    Self::gate(c, s, view, from_exit, self.feet_m, at_plane, height, before)
                {
                    self.blocked = Some(reason);
                    return false;
                }
                Passage {
                    feet: map_body(c, a, b, end, height) + b.normal * SKIN,
                    landing: map_body(c, a, b, at_plane, height),
                    velocity: a.map_direction(b, before),
                    from: a,
                    to: b,
                    level: floor_mouth(a) || floor_mouth(b),
                }
            }
            Crossing::Plane { a, .. } => {
                let drape = view.impact.drape.expect("molded mark");
                let depth = -(center1 - a.center_m).dot(a.normal);
                match drape_return(
                    c,
                    s,
                    view,
                    &drape,
                    self.feet_m,
                    at_plane,
                    height,
                    before,
                    depth,
                ) {
                    Ok(p) => p,
                    Err(reason) => {
                        self.blocked = Some(reason);
                        return false;
                    }
                }
            }
            Crossing::Face { face, x, .. } => {
                let drape = view.impact.drape.expect("molded mark");
                let depth = (face.point - center1).dot(face.normal);
                match drape_entry(c, s, view, &drape, face, x, at_plane, height, before, depth) {
                    Ok(p) => p,
                    Err(reason) => {
                        self.blocked = Some(reason);
                        return false;
                    }
                }
            }
        };
        // Validate egress in its own frame. The old source position can lie behind the
        // destination wall even on a valid crossing.
        if Self::collides(c, s, passage.feet, passage.feet, height, passage.velocity).0
            || events.len() >= 8
        {
            self.blocked = Some(MovementBlock::ExitBlocked);
            return false;
        }
        self.feet_m = passage.feet;
        self.velocity_m_s = passage.velocity;
        let turned = passage.from.map_direction(passage.to, self.forward);
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z).normalized();
        // The body stays upright; through a floor (or a horizontal face) it faces its new motion.
        self.forward = if passage.level {
            flat(passage.velocity)
                .or(flat(passage.to.normal))
                .or(flat(self.forward))
                .unwrap_or(Vec3::Z)
        } else {
            turned.normalized().unwrap_or(self.forward)
        };
        self.traversals += 1;
        events.push(Traversal {
            tick: s.tick,
            pair_id: view.id,
            from_exit,
            source_feet_m: at_plane,
            destination_feet_m: passage.landing,
            velocity_before_m_s: before,
            velocity_after_m_s: self.velocity_m_s,
            kinetic_energy_j: 0.5 * c.player.mass_kg * before.dot(before),
        });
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
    s.portals
        .iter()
        .filter(|v| v.passable() && v.impact.drape.is_none())
        .any(|v| {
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
    let open = |face: Face| s.is_some_and(|s| face_open(c, s, feet, height, face).is_some());
    if feet.y < c.world.ground_y_m - 1e-8
        && !s.is_some_and(|s| floor_open(c, s, feet, height))
        && !open(ground_face(c, feet))
    {
        return true;
    }
    c.world.obstacles.iter().any(|b| {
        box_overlaps(c, b, feet, height) && !box_faces(b, feet, height).into_iter().any(open)
    })
}
fn box_overlaps(c: &Config, b: &crate::scene::SolidBox, feet: Vec3, height: f64) -> bool {
    let radius = c.player.radius_m;
    let dx = (b.min_m.x - feet.x).max(0.0).max(feet.x - b.max_m.x);
    let dz = (b.min_m.z - feet.z).max(0.0).max(feet.z - b.max_m.z);
    let dy = (b.min_m.y - (feet.y + height - radius))
        .max(0.0)
        .max(feet.y + radius - b.max_m.y);
    dx * dx + dy * dy + dz * dz < radius * radius - 1e-10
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
    /// The target wall, which a molded mark can open.
    wall: bool,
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
    // Flat openings only: molded marks open the faces they wet (`face_open`).
    let paired = || {
        views
            .iter()
            .enumerate()
            .filter(|(_, v)| v.impact.drape.is_none())
            .filter_map(|(i, v)| v.pair.map(|p| (i, p)))
    };
    let all_paired = || {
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
        let role = if candidates.is_empty() && all_paired().next().is_some() {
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
            wall: true,
        });
    }
    for (i, p) in paired().filter(|(_, p)| floor_mouth(p.entry)) {
        out.push(Plane {
            mouth: p.entry,
            width: c.portal.width_m,
            height: c.portal.height_m,
            role: Role::Entry,
            candidates: vec![i],
            wall: false,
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
                candidates: all_paired()
                    .filter(|(_, p)| p.destination == destination)
                    .map(|(i, _)| i)
                    .collect(),
                wall: false,
            });
        }
    }
    out
}

// ---- Molded marks (family 57) ----

#[derive(Clone, Copy)]
enum Crossing {
    /// The center crosses a flat mouth plane (entry or exit).
    Plane {
        index: usize,
        from_exit: bool,
        a: Mouth,
        b: Mouth,
    },
    /// The center crosses a face of the terrain wet by a molded mark.
    Face { index: usize, face: Face, x: Vec3 },
}
/// Outcome of a crossing: where the body lands, its velocity, and the frames used.
struct Passage {
    feet: Vec3,
    landing: Vec3,
    velocity: Vec3,
    from: Mouth,
    to: Mouth,
    level: bool,
}
/// A face plane of the terrain: a point on it and its outward normal.
#[derive(Debug, Clone, Copy)]
struct Face {
    point: Vec3,
    normal: Vec3,
}
fn ground_face(c: &Config, feet: Vec3) -> Face {
    Face {
        point: Vec3::new(feet.x, c.world.ground_y_m, feet.z),
        normal: Vec3::Y,
    }
}
fn wall_face(c: &Config) -> Face {
    let w = crate::physics::ballistics::Wall::from_config(c);
    Face {
        point: w.center,
        normal: w.normal,
    }
}
/// The faces of a box that look at the body's center (the center is outside their plane);
/// with the center inside, the nearest face.
fn box_faces(b: &crate::scene::SolidBox, feet: Vec3, height: f64) -> Vec<Face> {
    let p = feet + Vec3::Y * (height * 0.5);
    let mut all = vec![];
    for (axis, lo, hi, v) in [
        (Vec3::new(1.0, 0.0, 0.0), b.min_m.x, b.max_m.x, p.x),
        (Vec3::Y, b.min_m.y, b.max_m.y, p.y),
        (Vec3::Z, b.min_m.z, b.max_m.z, p.z),
    ] {
        all.push((
            lo - v,
            Face {
                point: b.min_m,
                normal: -axis,
            },
        ));
        all.push((
            v - hi,
            Face {
                point: b.max_m,
                normal: axis,
            },
        ));
    }
    let outside: Vec<Face> = all
        .iter()
        .filter(|(out, _)| *out > 0.0)
        .map(|(_, f)| *f)
        .collect();
    if outside.is_empty() {
        let nearest = all
            .iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, f)| *f)
            .expect("six faces");
        vec![nearest]
    } else {
        outside
    }
}
/// Faces of the solids the upright capsule at `feet` overlaps.
fn touched_faces(c: &Config, feet: Vec3, height: f64) -> Vec<Face> {
    let mut out = vec![];
    if feet.y < c.world.ground_y_m - 1e-8 {
        out.push(ground_face(c, feet));
    }
    for b in &c.world.obstacles {
        if box_overlaps(c, b, feet, height) {
            out.extend(box_faces(b, feet, height));
        }
    }
    if c.world.wall_solid {
        let w = crate::physics::ballistics::Wall::from_config(c);
        let wall = Plane {
            mouth: Mouth::new(w.center, w.normal, w.up),
            width: w.width,
            height: w.height,
            role: Role::Solid,
            candidates: vec![],
            wall: true,
        };
        if wall.overlaps(feet, height, c.player.radius_m) {
            out.push(wall_face(c));
        }
    }
    out
}
/// Points of the body's cross-section on a face plane: a disk on a horizontal face, the
/// bounding rectangle of the projected capsule on a vertical one (conservative).
fn footprint(c: &Config, feet: Vec3, height: f64, face: Face) -> Vec<Vec3> {
    let r = c.player.radius_m + SKIN;
    let onto = |x: Vec3| x - face.normal * (x - face.point).dot(face.normal);
    if face.normal.y.abs() > 0.5 {
        let center = Vec3::new(feet.x, face.point.y, feet.z);
        let mut out = vec![center];
        for k in 0..8 {
            let a = std::f64::consts::TAU * f64::from(k) / 8.0;
            out.push(center + Vec3::new(a.cos() * r, 0.0, a.sin() * r));
        }
        out
    } else {
        let side = Vec3::Y.cross(face.normal).normalized().unwrap_or(Vec3::Z);
        let mut out = vec![];
        for (sx, sy) in [
            (0.0, 0.5),
            (-1.0, 0.0),
            (1.0, 0.0),
            (-1.0, 1.0),
            (1.0, 1.0),
            (-1.0, 0.5),
            (1.0, 0.5),
            (0.0, 0.0),
            (0.0, 1.0),
        ] {
            // The base sits a skin above the feet, off the floor it stands on.
            let y = SKIN * 2.0 + sy * (height - SKIN * 2.0);
            out.push(onto(feet + side * (sx * r) + Vec3::Y * y));
        }
        out
    }
}
/// The newest passable molded mark that wets the whole footprint of the body on `face`.
fn face_open(c: &Config, s: &Snapshot, feet: Vec3, height: f64, face: Face) -> Option<usize> {
    let points = footprint(c, feet, height, face);
    s.portals
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, v)| v.passable() && v.pair.is_some())
        .find(|(_, v)| {
            v.impact.drape.is_some_and(|d| {
                points
                    .iter()
                    .all(|&x| d.covers(c, x, face.normal, v.aperture))
            })
        })
        .map(|(i, _)| i)
}
/// Exit coordinates scale with the size of the two ellipses.
fn exit_scale(c: &Config, d: &crate::drape::Drape) -> [f64; 2] {
    [
        c.portal.width_m * 0.5 / d.semi_axes_m[0],
        c.portal.height_m * 0.5 / d.semi_axes_m[1],
    ]
}
fn supported_exit(c: &Config, m: Mouth) -> bool {
    m.up.dot(Vec3::Y) >= 1.0 - 1e-6
        || (floor_mouth(m) && (m.center_m.y - c.world.ground_y_m).abs() < 1e-6)
}
/// Into a molded mark: the center crosses `face` at `x`, `depth` past it. The Π coordinates
/// of `x` map to the exit; the velocity maps through the local frame of the face.
#[allow(clippy::too_many_arguments)]
fn drape_entry(
    c: &Config,
    s: &Snapshot,
    view: &PortalView,
    drape: &crate::drape::Drape,
    face: Face,
    x: Vec3,
    feet: Vec3,
    height: f64,
    velocity: Vec3,
    depth: f64,
) -> std::result::Result<Passage, MovementBlock> {
    let pair = view.pair.ok_or(MovementBlock::PortalInactive)?;
    let b = pair.exit;
    if !supported_exit(c, b) {
        return Err(MovementBlock::UnsupportedOrientation);
    }
    if (drape.center_m - b.center_m).length() < 4.0 * c.player.radius_m {
        return Err(MovementBlock::OverlappingMouths);
    }
    if face_open(c, s, feet, height, face).is_none() {
        return Err(MovementBlock::BodyDoesNotFit);
    }
    let into = -velocity.dot(face.normal);
    if floor_mouth(b) && into > 0.0 && into * into < 2.0 * c.earth.gravity_m_s2 * height {
        return Err(MovementBlock::TooSlowToRise);
    }
    let v = drape.virtual_mouth();
    let [u, w] = drape.plane(x);
    let [sx, sy] = exit_scale(c, drape);
    let offset = v.map_direction(b, v.right * (u * sx) + v.up * (w * sy));
    let half = Vec3::Y * (height * 0.5);
    let place = |offset: Vec3, depth: f64| {
        let mut feet = b.center_m + offset + b.normal * depth - half;
        if face.normal.y.abs() > 0.5 && !floor_mouth(b) {
            feet.y = feet.y.max(c.world.ground_y_m);
        }
        feet
    };
    // Project rule: the body comes out where it fits, sliding toward the exit's center
    // along the line to it (bisection on the offset scale).
    let fits = |k: f64| body_fits(c, b, place(offset * k, 0.0), height);
    let scale = if fits(1.0) {
        1.0
    } else if fits(0.0) {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..30 {
            let mid = 0.5 * (lo + hi);
            if fits(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    } else {
        return Err(MovementBlock::BodyDoesNotFit);
    };
    let offset = offset * scale;
    let landing = place(offset, 0.0);
    if static_blocked(c, Some(s), landing, height)
        || static_blocked(
            c,
            Some(s),
            landing + b.normal * (c.player.radius_m + SKIN),
            height,
        )
    {
        return Err(MovementBlock::ExitBlocked);
    }
    let local = drape.local_mouth(x, face.normal);
    Ok(Passage {
        feet: place(offset, depth.max(0.0) + SKIN),
        landing,
        velocity: local.map_direction(b, velocity),
        from: local,
        to: b,
        level: face.normal.y.abs() > 0.5 || floor_mouth(b),
    })
}
/// Back through the exit onto the terrain: the exit coordinates map to Π, and the jet line
/// there finds the wet face the body comes out of.
#[allow(clippy::too_many_arguments)]
fn drape_return(
    c: &Config,
    s: &Snapshot,
    view: &PortalView,
    drape: &crate::drape::Drape,
    approach_feet: Vec3,
    feet: Vec3,
    height: f64,
    velocity: Vec3,
    depth: f64,
) -> std::result::Result<Passage, MovementBlock> {
    let pair = view.pair.ok_or(MovementBlock::PortalInactive)?;
    let a = pair.exit;
    if !supported_exit(c, a) {
        return Err(MovementBlock::UnsupportedOrientation);
    }
    let half = Vec3::Y * (height * 0.5);
    if (approach_feet + half - a.center_m).dot(a.normal) <= 0.0 {
        return Err(MovementBlock::BackFace);
    }
    let center = feet + half;
    let projected = feet - a.normal * (center - a.center_m).dot(a.normal);
    if !body_fits(c, a, projected, height) {
        return Err(MovementBlock::BodyDoesNotFit);
    }
    let v = drape.virtual_mouth();
    let back = a.map_direction(v, projected + half - a.center_m);
    let [sx, sy] = exit_scale(c, drape);
    let uv = [back.dot(v.right) / sx, back.dot(v.up) / sy];
    let (x, normal) = drape
        .surface_point(c, uv, view.aperture)
        .ok_or(MovementBlock::ExitBlocked)?;
    let local = drape.local_mouth(x, normal);
    let after = a.map_direction(local, velocity);
    // Rising out of a horizontal face is a climb: v²/(2g) ≥ h.
    let up = after.dot(normal);
    if normal.y > 0.5 && up * up < 2.0 * c.earth.gravity_m_s2 * height {
        return Err(MovementBlock::TooSlowToRise);
    }
    let place = |depth: f64| {
        let mut feet = x + normal * depth - half;
        if normal.y.abs() <= 0.5 {
            feet.y = feet.y.max(c.world.ground_y_m);
        }
        feet
    };
    let landing = place(0.0);
    let face = Face { point: x, normal };
    if face_open(c, s, landing, height, face).is_none() {
        return Err(MovementBlock::BodyDoesNotFit);
    }
    let feet = place(depth.max(0.0) + SKIN);
    if static_blocked(c, Some(s), feet, height) {
        return Err(MovementBlock::ExitBlocked);
    }
    Ok(Passage {
        feet,
        landing,
        velocity: after,
        from: a,
        to: local,
        level: normal.y.abs() > 0.5 || floor_mouth(a),
    })
}
/// Whether a passable molded mark wets the point of a touched face facing the body's center.
fn partly_wet(c: &Config, s: &Snapshot, feet: Vec3, height: f64) -> bool {
    let center = feet + Vec3::Y * (height * 0.5);
    touched_faces(c, feet, height).into_iter().any(|face| {
        let x = center - face.normal * (center - face.point).dot(face.normal);
        s.portals.iter().any(|v| {
            v.passable()
                && v.impact
                    .drape
                    .is_some_and(|d| d.covers(c, x, face.normal, v.aperture))
        })
    })
}
