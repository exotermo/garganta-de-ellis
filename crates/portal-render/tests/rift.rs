use portal_core::rift_settings::RiftSettings;
use portal_render::rift::{sample, slit_width};

#[test]
fn compact_potential_gradient_matches_independent_finite_differences() {
    let c = RiftSettings {
        twist: 0.0,
        ripple: 0.0,
        ..Default::default()
    };
    let h = 1e-6;
    for q in [[0.0, 0.0], [0.1, -0.2], [0.8, 0.5], [-1.4, 0.3], [2.1, 0.2]] {
        let value = sample(&c, q, 0.7, 1.0);
        for axis in 0..2 {
            let mut plus = q;
            let mut minus = q;
            plus[axis] += h;
            minus[axis] -= h;
            let numeric = (sample(&c, plus, 0.7, 1.0).potential
                - sample(&c, minus, 0.7, 1.0).potential)
                / (2.0 * h);
            assert!(
                (value.gradient[axis] - numeric).abs() < 1e-8,
                "q={q:?} axis={axis}: analytic={} numeric={numeric}",
                value.gradient[axis]
            );
        }
        let opposite = sample(&c, [-q[0], -q[1]], 0.7, 1.0);
        assert!((opposite.potential - value.potential).abs() < 1e-14);
        assert!((opposite.gradient[0] + value.gradient[0]).abs() < 1e-14);
    }
}

#[test]
fn lens_has_compact_support_finite_center_and_identity_limits() {
    let c = RiftSettings::default();
    assert_eq!(sample(&c, [0.0, 0.0], 1.0, 0.0).displacement, [0.0; 2]);
    for (q, a, t) in [
        ([0.2, 0.1], 0.0, 1.0),
        ([2.4, 0.0], 1.0, 0.0),
        ([20.0, -20.0], 1.0, 0.0),
        ([f64::NAN, 0.0], 1.0, 0.0),
        ([0.2, 0.1], 1.0, f64::NAN),
    ] {
        let s = sample(&c, q, a, t);
        assert_eq!(s.displacement, [0.0; 2]);
        assert_eq!(s.potential, 0.0);
    }
    let near_edge = sample(&c, [c.falloff_radius - 1e-6, 0.0], 1.0, 2.0);
    assert!(near_edge.gradient[0].abs() < 1e-10);
    assert!(near_edge.displacement[0].abs() < 1e-10);
    let disabled = RiftSettings {
        enabled: false,
        ..c
    };
    assert_eq!(
        sample(&disabled, [0.2, 0.3], 1.0, 0.0).displacement,
        [0.0; 2]
    );
    assert_eq!(slit_width(&disabled, 0.1), 1.0);
}

#[test]
fn animated_field_is_bounded_and_slit_opens_continuously() {
    let c = RiftSettings {
        strength: 0.4,
        core_radius: 0.1,
        twist: 0.2,
        ripple: 0.15,
        ..Default::default()
    };
    for a in [0.01, 0.25, 0.5, 1.0] {
        for time in [0.0, 1.0, 4095.0, 4096.0, 1e6] {
            for x in -20..=20 {
                for y in -20..=20 {
                    let q = [f64::from(x) * 0.12, f64::from(y) * 0.12];
                    let s = sample(&c, q, a, time);
                    assert!(s.potential.is_finite());
                    assert!(s.displacement.iter().all(|v| v.is_finite()));
                    assert!(s.displacement[0].hypot(s.displacement[1]) <= 0.45 + 1e-12);
                    assert_eq!(s.displacement, sample(&c, q, a, time).displacement);
                }
            }
        }
    }
    assert_eq!(slit_width(&c, 0.0), c.slit_width_ratio);
    assert_eq!(slit_width(&c, 1.0), 1.0);
    let widths: Vec<_> = (0..=100)
        .map(|i| slit_width(&c, f64::from(i) / 100.0))
        .collect();
    assert!(widths.windows(2).all(|w| w[1] >= w[0]));
    assert_ne!(
        sample(&c, [0.7, 0.3], 0.8, 1.0).displacement,
        sample(&c, [0.7, 0.3], 0.8, 1.1).displacement
    );
}
