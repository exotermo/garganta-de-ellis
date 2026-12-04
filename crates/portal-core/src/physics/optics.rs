//! Static Ellis optical reference, normalized by b. Not a formation/stability model.
//! Derivation, null constraint and endpoint convention: MathML folders 14–17.
use crate::config::RenderConfig;
use serde::Serialize;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RayStatus {
    Source,
    Destination,
    Unresolved,
    Invalid,
}
#[derive(Debug, Copy, Clone)]
pub struct TraceSettings {
    pub step: f64,
    pub cutoff: f64,
    pub max_steps: u32,
}
impl From<&RenderConfig> for TraceSettings {
    fn from(c: &RenderConfig) -> Self {
        Self {
            step: c.ray_step,
            cutoff: c.ray_cutoff,
            max_steps: c.max_ray_steps,
        }
    }
}
#[derive(Debug, Copy, Clone, Serialize)]
pub struct RayResult {
    pub status: RayStatus,
    pub angle: f64,
    pub steps: u32,
    pub max_constraint_error: f64,
}
#[derive(Debug, Copy, Clone)]
struct Orbit {
    q: f64,
    p: f64,
    phi: f64,
}
impl Orbit {
    fn offset(self, d: Self, h: f64) -> Self {
        Self {
            q: self.q + d.q * h,
            p: self.p + d.p * h,
            phi: self.phi + d.phi * h,
        }
    }
    fn derivative(self, j: f64) -> Self {
        let r2 = 1.0 + self.q * self.q;
        Self {
            q: self.p,
            p: self.q * j * j / (r2 * r2),
            phi: j / r2,
        }
    }
    fn step(self, j: f64, h: f64) -> Self {
        let a = self.derivative(j);
        let b = self.offset(a, h * 0.5).derivative(j);
        let c = self.offset(b, h * 0.5).derivative(j);
        let d = self.offset(c, h).derivative(j);
        Self {
            q: self.q + h * (a.q + 2.0 * b.q + 2.0 * c.q + d.q) / 6.0,
            p: self.p + h * (a.p + 2.0 * b.p + 2.0 * c.p + d.p) / 6.0,
            phi: self.phi + h * (a.phi + 2.0 * b.phi + 2.0 * c.phi + d.phi) / 6.0,
        }
    }
}
/// q0=ell0/b, j=L/b, p0=dell/ds; initial null constraint must equal 1.
/// Sky angle uses an outward radial basis on each asymptotic end.
pub fn trace_ellis(q0: f64, j: f64, p0: f64, settings: TraceSettings) -> RayResult {
    let result = |status, steps, error| RayResult {
        status,
        angle: 0.0,
        steps,
        max_constraint_error: error,
    };
    if !q0.is_finite()
        || !j.is_finite()
        || !p0.is_finite()
        || !settings.step.is_finite()
        || settings.step <= 0.0
        || settings.step > 0.1
        || !settings.cutoff.is_finite()
        || settings.cutoff <= q0.abs()
        || settings.max_steps == 0
    {
        return result(RayStatus::Invalid, 0, 0.0);
    }
    let initial = (p0 * p0 + j * j / (1.0 + q0 * q0) - 1.0).abs();
    if initial > 1e-9 {
        return result(RayStatus::Invalid, 0, initial);
    }
    let mut s = Orbit {
        q: q0,
        p: p0,
        phi: 0.0,
    };
    let mut error = initial;
    for step in 0..settings.max_steps {
        if s.q.abs() >= settings.cutoff && s.q * s.p > 0.0 {
            // Tangential component decreases as |q| grows; both skies point outward.
            let angle = s.phi + (j / (1.0 + s.q * s.q).sqrt()).atan2(s.p * s.q.signum());
            let status = if error > 1e-5 {
                RayStatus::Unresolved
            } else if s.q > 0.0 {
                RayStatus::Source
            } else {
                RayStatus::Destination
            };
            return RayResult {
                status,
                angle,
                steps: step,
                max_constraint_error: error,
            };
        }
        s = s.step(j, settings.step);
        let residual = (s.p * s.p + j * j / (1.0 + s.q * s.q) - 1.0).abs();
        if !residual.is_finite() || !s.phi.is_finite() {
            return result(RayStatus::Unresolved, step + 1, f64::MAX);
        }
        error = error.max(residual);
    }
    RayResult {
        status: RayStatus::Unresolved,
        angle: s.phi,
        steps: settings.max_steps,
        max_constraint_error: error,
    }
}
