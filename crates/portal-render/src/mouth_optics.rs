//! Light at the open mouth (family 58): CPU reference of what `mouth.wgsl` draws.
//!
//! The open mouth is a free film of gel, `h_p` thick (family 57), spanning the throat. Its
//! visible optics are those of a thin film, not of a deep liquid:
//!
//! - Fresnel reflection at both faces and Airy interference for the film thickness
//!   (`δ = 4π n h cos θ_t / λ`), evaluated at three wavelengths for the colour;
//! - absorption by Beer–Lambert along `h/cos θ_t` (negligible for micrometre films);
//! - antisymmetric (flexural) waves of a free film, `c = √(2σ/(ρh))` (Taylor 1959),
//!   damped by the apparent Herschel–Bulkley viscosity at the wave shear rate;
//! - outside the mouth, the bending of light by the Ellis throat of radius `a`,
//!   `α(b) = 2K(a/b) − π` for impact parameter `b > a`.
//!
//! The throat geometry and its tie to the fluid are project hypotheses (fictional field);
//! the film optics and the Ellis deflection are standard results applied to them.
use std::f64::consts::PI;

/// Wavelengths used for the red, green and blue channels, in metres.
pub const RGB_WAVELENGTHS_M: [f64; 3] = [650e-9, 550e-9, 450e-9];

/// Complete elliptic integral of the first kind, `K(k)` with modulus `k`, by the
/// arithmetic–geometric mean: `K = π / (2·AGM(1, √(1−k²)))`.
pub fn elliptic_k(k: f64) -> f64 {
    if !(0.0..1.0).contains(&k) {
        return f64::INFINITY;
    }
    let (mut a, mut b) = (1.0_f64, (1.0 - k * k).sqrt());
    for _ in 0..32 {
        if (a - b).abs() <= 1e-15 * a {
            break;
        }
        (a, b) = (0.5 * (a + b), (a * b).sqrt());
    }
    PI / (2.0 * a)
}

/// Deflection of a light ray passing an Ellis throat of radius `a` at impact parameter
/// `b`, in radians, for `ρ = b/a > 1`: `α = 2K(1/ρ) − π`. Diverges at the photon sphere
/// `ρ → 1` and falls as `π/(4ρ²)` far away.
pub fn ellis_deflection(rho: f64) -> f64 {
    if rho <= 1.0 {
        f64::INFINITY
    } else {
        2.0 * elliptic_k(1.0 / rho) - PI
    }
}

/// Reflectance of a free film of index `n` and thickness `h` in air, at wavelength `λ` and
/// incidence cosine `cos_i`, averaged over s and p polarisation (Airy summation).
pub fn film_reflectance(n: f64, h: f64, wavelength: f64, cos_i: f64) -> f64 {
    let cos_i = cos_i.clamp(1e-6, 1.0);
    let sin_t2 = (1.0 - cos_i * cos_i) / (n * n);
    let cos_t = (1.0 - sin_t2).max(0.0).sqrt();
    let rs = (cos_i - n * cos_t) / (cos_i + n * cos_t);
    let rp = (n * cos_i - cos_t) / (n * cos_i + cos_t);
    let delta = 4.0 * PI * n * h * cos_t / wavelength;
    let airy = |r: f64| {
        let r2 = r * r;
        let s = (0.5 * delta).sin().powi(2);
        4.0 * r2 * s / ((1.0 - r2).powi(2) + 4.0 * r2 * s)
    };
    0.5 * (airy(rs) + airy(rp))
}

/// Speed of the antisymmetric (flexural) wave on a free film, `c = √(2σ/(ρh))`, valid for
/// wavelengths much longer than the thickness.
pub fn film_wave_speed(surface_tension_n_m: f64, density_kg_m3: f64, thickness_m: f64) -> f64 {
    (2.0 * surface_tension_n_m / (density_kg_m3 * thickness_m)).sqrt()
}

/// Amplitude damping rate of a film wave of wavenumber `k`, from the Herschel–Bulkley
/// apparent viscosity at the wave's shear rate `γ̇ ≈ ω = c·k`:
/// `μ = τ_y/γ̇ + K·γ̇^(n−1)`, `Γ = 2(μ/ρ)k²`.
pub fn film_wave_damping(c: &portal_core::Config, speed_m_s: f64, k: f64) -> f64 {
    let f = &c.fluid;
    let rate = (speed_m_s * k).max(1e-9);
    let mu = f.yield_stress_pa / rate + f.consistency_pa_sn * rate.powf(f.flow_index - 1.0);
    2.0 * mu / f.density_kg_m3 * k * k
}

/// Film thickness the mouth uses: `portal.film_thickness_m`, or the profile dose over the
/// ellipse area when it is zero (family 57).
pub fn mouth_film_thickness(c: &portal_core::Config) -> f64 {
    c.fluid.shot_ml * 1e-6 / portal_core::drape::mark_area(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use portal_core::physics::optics::{RayStatus, TraceSettings, trace_ellis};

    #[test]
    fn elliptic_k_matches_known_values() {
        assert!((elliptic_k(0.0) - PI / 2.0).abs() < 1e-15);
        // K(1/√2) = Γ(1/4)² / (4√π).
        assert!((elliptic_k(0.5_f64.sqrt()) - 1.854_074_677_301_372).abs() < 1e-13);
    }
    #[test]
    fn ellis_deflection_agrees_with_the_null_geodesic_tracer() {
        let settings = TraceSettings {
            step: 0.002,
            cutoff: 400.0,
            max_steps: 2_000_000,
        };
        for rho in [1.5_f64, 2.0, 3.0] {
            let q0: f64 = 399.0;
            let p0 = -(1.0 - rho * rho / (1.0 + q0 * q0)).sqrt();
            let ray = trace_ellis(q0, rho, p0, settings);
            assert_eq!(ray.status, RayStatus::Source);
            let incoming = (rho / (1.0 + q0 * q0).sqrt()).atan2(-p0);
            let traced = ray.angle + incoming - PI;
            let exact = ellis_deflection(rho);
            assert!(
                (traced - exact).abs() < 2e-3 * exact.max(0.05),
                "ρ={rho}: {traced} vs {exact}"
            );
        }
        // Far field: α ≈ π/(4ρ²).
        let far = ellis_deflection(50.0);
        assert!((far / (PI / (4.0 * 2500.0)) - 1.0).abs() < 1e-3);
    }
    #[test]
    fn a_thin_film_reflects_like_two_faces_on_average_and_vanishes_when_thin() {
        let n: f64 = 1.333;
        let r0 = ((n - 1.0) / (n + 1.0)).powi(2);
        // Average over one fringe → incoherent sum 2R/(1+R).
        let lambda = 550e-9;
        let samples = 4000;
        let mean: f64 = (0..samples)
            .map(|i| {
                let h = 9.744e-6 + lambda / (2.0 * n) * i as f64 / samples as f64;
                film_reflectance(n, h, lambda, 1.0)
            })
            .sum::<f64>()
            / samples as f64;
        assert!((mean - 2.0 * r0 / (1.0 + r0)).abs() < 1e-3, "{mean}");
        assert!(film_reflectance(n, 1e-10, lambda, 1.0) < 1e-6);
        // Grazing light is almost fully reflected.
        assert!(film_reflectance(n, 9.744e-6, lambda, 0.01) > 0.8);
    }
    #[test]
    fn the_co2_mouth_film_carries_slow_waves_that_die_quickly() {
        let c = portal_core::Config::from_toml(include_str!("../../../config/handheld/co2.toml"))
            .unwrap();
        let h = mouth_film_thickness(&c);
        assert!((h - 9.744e-6).abs() < 1e-9);
        let speed = film_wave_speed(c.fluid.surface_tension_n_m, c.fluid.density_kg_m3, h);
        assert!((speed - 3.20355).abs() < 1e-4, "{speed}");
        // λ = 30 cm: decays in a fraction of a second.
        let k = 2.0 * PI / 0.3;
        let damping = film_wave_damping(&c, speed, k);
        assert!(damping > 1.0 && damping < 100.0, "{damping}");
    }
}
