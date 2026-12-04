//! f64 reference of the artistic GPU phase screen. This is not an Einstein solver.
use portal_core::rift_settings::RiftSettings;

#[derive(Debug, Clone, Copy, Default)]
pub struct RiftSample {
    pub potential: f64,
    /// Exact gradient of the compact potential, before optional artistic motion/clamping.
    pub gradient: [f64; 2],
    pub displacement: [f64; 2],
}
/// q is measured in final ellipse semiaxes multiplied by sqrt(aperture).
pub fn sample(c: &RiftSettings, q: [f64; 2], aperture: f64, time_s: f64) -> RiftSample {
    if !c.enabled
        || !q.iter().all(|v| v.is_finite())
        || !time_s.is_finite()
        || !aperture.is_finite()
        || !(0.0..=1.0).contains(&aperture)
        || aperture <= 1e-5
    {
        return RiftSample::default();
    }
    let r2 = q[0] * q[0] + q[1] * q[1];
    let support2 = c.falloff_radius * c.falloff_radius;
    if r2 >= support2 {
        return RiftSample::default();
    }
    let core2 = c.core_radius * c.core_radius;
    let w = 1.0 - r2 / support2;
    let logarithm = (r2 / core2).ln_1p();
    let k = c.strength * aperture.sqrt();
    let potential = 0.5 * k * logarithm * w.powi(3);
    let factor = k * (w.powi(3) / (r2 + core2) - 3.0 * w.powi(2) * logarithm / support2);
    let gradient = [factor * q[0], factor * q[1]];
    let radius = r2.sqrt();
    let t = time_s.rem_euclid(4096.0);
    let motion = aperture.sqrt() * w.powi(3);
    let twist = c.twist * motion * (1.8 * t + 4.0 * radius).sin();
    let ripple = c.ripple
        * motion
        * (22.0 * radius - 7.0 * t).sin()
        * (-((radius - 1.0) / 0.6).powi(2)).exp()
        / (r2 + core2).sqrt();
    let mut displacement = [
        -gradient[0] - q[1] * twist + q[0] * ripple,
        -gradient[1] + q[0] * twist + q[1] * ripple,
    ];
    let length = displacement[0].hypot(displacement[1]);
    let scale = (0.45 / length.max(1e-12)).min(1.0);
    for d in &mut displacement {
        *d *= scale;
    }
    RiftSample {
        potential,
        gradient,
        displacement,
    }
}

pub fn slit_width(c: &RiftSettings, aperture: f64) -> f64 {
    if !c.enabled {
        return 1.0;
    }
    let x = ((aperture - 0.04) / 0.81).clamp(0.0, 1.0);
    c.slit_width_ratio + (1.0 - c.slit_width_ratio) * x * x * (3.0 - 2.0 * x)
}
