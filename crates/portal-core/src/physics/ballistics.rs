use crate::{Config, config::GravityModel, math::Vec3, physics::G};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
pub struct Body {
    pub position: Vec3,
    pub velocity: Vec3,
}
#[derive(Debug, Copy, Clone)]
pub struct Ballistics {
    pub mass_kg: f64,
    pub area_m2: f64,
    pub drag_coefficient: f64,
    pub air_density: f64,
    pub wind: Vec3,
    pub gust_amplitude: Vec3,
    pub gust_period_s: f64,
    pub gust_phase_rad: f64,
    pub gravity: f64,
    pub gravity_model: GravityModel,
    pub earth_mass: f64,
    pub earth_radius: f64,
}
impl Ballistics {
    /// Requires a configuration accepted by Config::validate.
    pub fn from_config(c: &Config) -> Self {
        let volume = c.fluid.shot_ml * 1e-6;
        let radius = (3.0 * volume / (4.0 * std::f64::consts::PI)).cbrt();
        Self {
            mass_kg: volume * c.fluid.density_kg_m3,
            area_m2: std::f64::consts::PI * radius * radius,
            drag_coefficient: c.fluid.drag_coefficient,
            air_density: c.environment.density_kg_m3(c.earth.air_density_kg_m3),
            wind: c.earth.wind_m_s,
            gust_amplitude: c.environment.gust_amplitude_m_s,
            gust_period_s: c.environment.gust_period_s,
            gust_phase_rad: c.environment.gust_phase_rad,
            gravity: c.earth.gravity_m_s2,
            gravity_model: c.earth.gravity_model,
            earth_mass: c.earth.mass_kg,
            earth_radius: c.earth.radius_m,
        }
    }
    /// Conservative explicit-step guard for quadratic drag. Reject under-resolved
    /// regimes rather than interpreting integrator blow-up as a physical collision.
    pub fn step_is_resolved(&self, body: Body, h: f64) -> bool {
        let rate = 0.5 * self.air_density * self.drag_coefficient * self.area_m2 / self.mass_kg
            * ((body.velocity - self.wind).length()
                + self.gust_amplitude.length()
                + self.gravity.abs() * h);
        h.is_finite()
            && h >= 0.0
            && rate.is_finite()
            && rate * h <= 0.5
            && (self.gust_amplitude.length() == 0.0 || h <= self.gust_period_s / 32.0)
    }
    pub fn acceleration(&self, b: Body) -> Vec3 {
        self.acceleration_at(b, 0.0)
    }
    pub fn wind_at(&self, time_s: f64) -> Vec3 {
        self.wind
            + self.gust_amplitude
                * (std::f64::consts::TAU * time_s / self.gust_period_s + self.gust_phase_rad).sin()
    }
    pub fn acceleration_at(&self, b: Body, time_s: f64) -> Vec3 {
        let gravity = match self.gravity_model {
            GravityModel::Uniform => Vec3::new(0.0, -self.gravity, 0.0),
            GravityModel::Central => {
                let r = b.position + Vec3::Y * self.earth_radius;
                r * (-G * self.earth_mass / r.length().powi(3))
            }
        };
        let u = b.velocity - self.wind_at(time_s);
        gravity
            + u * (-0.5 * self.air_density * self.drag_coefficient * self.area_m2 * u.length()
                / self.mass_kg)
    }
    /// Classical coupled RK4; positive h in seconds, SI body state.
    pub fn advance(&self, b: Body, h: f64) -> Body {
        self.advance_at(b, h, 0.0)
    }
    /// Time-dependent coupled RK4, sampling gusts at every RK stage.
    pub fn advance_at(&self, b: Body, h: f64, time_s: f64) -> Body {
        let evaluate = |d: Body, f: f64| Body {
            position: b.position + d.position * f,
            velocity: b.velocity + d.velocity * f,
        };
        let derivative = |s: Body, time: f64| Body {
            position: s.velocity,
            velocity: self.acceleration_at(s, time),
        };
        let k1 = derivative(b, time_s);
        let k2 = derivative(evaluate(k1, h * 0.5), time_s + h * 0.5);
        let k3 = derivative(evaluate(k2, h * 0.5), time_s + h * 0.5);
        let k4 = derivative(evaluate(k3, h), time_s + h);
        Body {
            position: b.position
                + (k1.position + k2.position * 2.0 + k3.position * 2.0 + k4.position) * (h / 6.0),
            velocity: b.velocity
                + (k1.velocity + k2.velocity * 2.0 + k3.velocity * 2.0 + k4.velocity) * (h / 6.0),
        }
    }
    /// Refines a crossing of an infinite plane using independent substeps from b.
    /// Returns earliest bracketed crossing within this step; tangency is not a sign crossing.
    pub fn crossing(&self, b: Body, h: f64, point: Vec3, normal: Vec3) -> Option<(f64, Body)> {
        self.crossing_at(b, h, point, normal, 0.0)
    }
    pub fn crossing_at(
        &self,
        b: Body,
        h: f64,
        point: Vec3,
        normal: Vec3,
        time_s: f64,
    ) -> Option<(f64, Body)> {
        let signed = |body: Body| (body.position - point).dot(normal);
        let d0 = signed(b);
        let end = self.advance_at(b, h, time_s);
        if !end.position.is_finite() || !end.velocity.is_finite() {
            return None;
        }
        let d1 = signed(end);
        if d0.abs() < 1e-10 {
            return Some((0.0, b));
        }
        if d0.is_sign_positive() == d1.is_sign_positive() && d1.abs() > 1e-10 {
            return None;
        }
        let mut lo = 0.0;
        let mut hi = h;
        for _ in 0..40 {
            if hi - lo < 1e-10 {
                break;
            }
            let mid = (lo + hi) * 0.5;
            let dm = signed(self.advance_at(b, mid, time_s));
            if dm.is_sign_positive() == d0.is_sign_positive() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let time = (lo + hi) * 0.5;
        Some((time, self.advance_at(b, time, time_s)))
    }
}

#[derive(Debug, Copy, Clone)]
pub struct Wall {
    pub center: Vec3,
    pub normal: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub width: f64,
    pub height: f64,
}
impl Wall {
    pub fn from_config(c: &Config) -> Self {
        let normal = c
            .world
            .wall_normal
            .normalized()
            .expect("validated wall normal");
        let helper = if normal.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::Z
        };
        let right = normal
            .cross(helper)
            .normalized()
            .expect("nonparallel helper");
        let up = right.cross(normal);
        Self {
            center: c.world.wall_center_m,
            normal,
            right,
            up,
            width: c.world.wall_width_m,
            height: c.world.wall_height_m,
        }
    }
    pub fn fits(&self, point: Vec3, half_width: f64, half_height: f64) -> bool {
        let p = point - self.center;
        p.dot(self.right).abs() + half_width <= self.width * 0.5 + 1e-9
            && p.dot(self.up).abs() + half_height <= self.height * 0.5 + 1e-9
    }
    /// Center of the opening anchored at the fluid mark `point`, or None if it cannot fit.
    /// Without `portal.slide_to_fit` the opening is centered on the mark. With it, the
    /// center is the mark clamped into the region where the opening fits (the nearest
    /// such center), accepted only if the mark stays inside the opening ellipse with half
    /// axes reduced by `anchor_margin_m`: `(Δx/(a−m))² + (Δy/(b−m))² ≤ 1`.
    pub fn opening_center(&self, c: &Config, point: Vec3) -> Option<Vec3> {
        let (a, b) = (c.portal.width_m * 0.5, c.portal.height_m * 0.5);
        if !c.portal.slide_to_fit {
            return self.fits(point, a, b).then_some(point);
        }
        let (lx, ly) = (self.width * 0.5 - a, self.height * 0.5 - b);
        if lx < -1e-9 || ly < -1e-9 {
            return None;
        }
        let p = point - self.center;
        let (x, y) = (p.dot(self.right), p.dot(self.up));
        let (cx, cy) = (
            x.clamp(-lx.max(0.0), lx.max(0.0)),
            y.clamp(-ly.max(0.0), ly.max(0.0)),
        );
        let (dx, dy) = (x - cx, y - cy);
        let (ax, ay) = (a - c.portal.anchor_margin_m, b - c.portal.anchor_margin_m);
        let inside = if ax <= 0.0 || ay <= 0.0 {
            dx.abs() <= 1e-9 && dy.abs() <= 1e-9
        } else {
            (dx / ax).powi(2) + (dy / ay).powi(2) <= 1.0 + 1e-12
        };
        inside.then(|| point - self.right * dx - self.up * dy)
    }
}

/// Predicts a point impact on the configured finite wall, accounting for earlier ground contact.
/// It deliberately does not turn an absent impact into a zero-distance sample.
pub fn predict_wall_impact(c: &Config, aim: Vec3, speed: f64) -> crate::Result<(f64, Body)> {
    predict_wall_impact_at(c, aim, speed, 0.0)
}
pub fn predict_wall_impact_at(
    c: &Config,
    aim: Vec3,
    speed: f64,
    launch_s: f64,
) -> crate::Result<(f64, Body)> {
    predict_impact_on(c, aim, speed, launch_s, |s| {
        s == crate::scene::Surface::TargetWall
    })
    .map(|(t, body, _)| (t, body))
}
/// First predicted contact on a face that accepts an opening (`opening::accepts`).
pub fn predict_impact_at(
    c: &Config,
    aim: Vec3,
    speed: f64,
    launch_s: f64,
) -> crate::Result<(f64, Body, crate::scene::Surface)> {
    predict_impact_on(c, aim, speed, launch_s, |s| crate::opening::accepts(c, s))
}
fn predict_impact_on(
    c: &Config,
    aim: Vec3,
    speed: f64,
    launch_s: f64,
    accept: impl Fn(crate::scene::Surface) -> bool,
) -> crate::Result<(f64, Body, crate::scene::Surface)> {
    c.validate()?;
    if !launch_s.is_finite() || !(0.0..=1e9).contains(&launch_s) {
        return Err(crate::Error("invalid prediction launch time".into()));
    }
    let direction = aim
        .normalized()
        .ok_or_else(|| crate::Error("invalid prediction aim".into()))?;
    if !speed.is_finite() || speed <= 0.0 || speed > 1000.0 {
        return Err(crate::Error("prediction speed outside (0,1000] m/s".into()));
    }
    let model = Ballistics::from_config(c);
    let mut body = Body {
        position: c.world.emitter_m,
        velocity: direction * speed,
    };
    let mut time = 0.0;
    let mut steps = 0;
    while time < c.simulation.max_flight_s {
        steps += 1;
        if steps > 200000 {
            return Err(crate::Error(
                "prediction integration budget exceeded".into(),
            ));
        }
        let dt = c.simulation.step_s.min(c.simulation.max_flight_s - time);
        if !model.step_is_resolved(body, dt) {
            return Err(crate::Error(
                "drag under-resolved by configured step".into(),
            ));
        }
        if let Some(hit) = crate::scene::first_contact(c, &model, body, launch_s + time, dt) {
            use crate::scene::Surface;
            if hit.surface != Surface::OutsideWall && accept(hit.surface) {
                return Ok((time + hit.dt_s, hit.body, hit.surface));
            }
            return Err(crate::Error(match hit.surface {
                Surface::Ground => "ground reached before wall".into(),
                Surface::OutsideWall => "predicted impact outside finite wall".into(),
                Surface::Obstacle { index } => format!(
                    "solid obstacle {} reached before wall",
                    c.world.obstacles[index].id
                ),
                Surface::TargetWall => "target wall does not accept an opening".into(),
            }));
        }
        body = model.advance_at(body, dt, launch_s + time);
        time += dt;
        if !body.position.is_finite() || !body.velocity.is_finite() {
            return Err(crate::Error(
                "numerically unstable prediction; refine parameters/step".into(),
            ));
        }
    }
    Err(crate::Error("no wall impact before flight timeout".into()))
}
