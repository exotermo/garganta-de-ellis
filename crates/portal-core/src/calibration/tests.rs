use super::*;

#[test]
fn recovers_synthetic_parameters_volume_and_preserves_config() {
    let base = Config::default();
    let original = base.to_toml().unwrap();
    let (data, truth) = synthetic_example(&base).unwrap();
    let report = calibrate(&base, &data, &Options::default()).unwrap();
    assert!(report.acceptance_passed, "{:?}", report);
    assert!(!report.experimental_calibration);
    assert!(
        (report.candidate_config.fluid.muzzle_speed_m_s - truth.fluid.muzzle_speed_m_s).abs()
            < 0.03
    );
    assert!(
        (report.candidate_config.fluid.drag_coefficient - truth.fluid.drag_coefficient).abs()
            < 0.005
    );
    assert!((report.volume.unwrap().mean_ml - 18.0).abs() < 1e-10);
    assert!(report.validation_after.rmse_position_m < 0.002);
    assert_eq!(base.to_toml().unwrap(), original);
}

#[test]
fn held_out_observations_and_volumes_never_change_fitted_parameters() {
    let base = Config::default();
    let (mut data, _) = synthetic_example(&base).unwrap();
    let first = calibrate(&base, &data, &Options::default()).unwrap();
    for shot in data
        .shots
        .iter_mut()
        .filter(|s| s.split == Split::Validation)
    {
        shot.measured_volume_ml = Some(30.0);
        for sample in &mut shot.observations {
            sample.position_m.x += 0.5;
        }
    }
    let second = calibrate(&base, &data, &Options::default()).unwrap();
    assert_eq!(
        first.candidate_config.to_toml().unwrap(),
        second.candidate_config.to_toml().unwrap()
    );
    assert!(!second.acceptance_passed);
    assert!(
        second
            .rejection_reasons
            .iter()
            .any(|r| r == "held_out_rmse_above_limit")
    );
}

#[test]
fn speed_only_agrees_with_independent_analytic_free_fall() {
    let mut base = Config::default();
    base.fluid.drag_coefficient = 0.0;
    let (mut data, _) = synthetic_example(&base).unwrap();
    for shot in &mut data.shots {
        shot.measured_volume_ml = None;
        for observation in &mut shot.observations {
            let t = observation.time_s;
            observation.position_m = shot.emitter_m
                + shot.aim.normalized().unwrap() * (53.0 * t)
                + Vec3::new(0.0, -0.5 * base.earth.gravity_m_s2 * t * t, 0.0);
        }
    }
    let options = Options {
        parameters: Parameters::Speed,
        ..Options::default()
    };
    let report = calibrate(&base, &data, &options).unwrap();
    assert!(report.acceptance_passed, "{:?}", report.optimization);
    assert!((report.candidate_config.fluid.muzzle_speed_m_s - 53.0).abs() < 1e-6);
    assert_eq!(report.candidate_config.fluid.drag_coefficient, 0.0);
}

#[test]
fn rejects_rank_deficiency_and_parameter_bounds() {
    let mut base = Config::default();
    base.earth.air_density_kg_m3 = 0.0;
    let (data, _) = synthetic_example(&base).unwrap();
    let report = calibrate(&base, &data, &Options::default()).unwrap();
    assert!(!report.acceptance_passed);
    assert!(!report.optimization.identifiable);
    let base = Config::default();
    let (data, _) = synthetic_example(&base).unwrap();
    let report = calibrate(
        &base,
        &data,
        &Options {
            speed_bounds_m_s: [1.0, 42.0],
            ..Options::default()
        },
    )
    .unwrap();
    assert!(!report.acceptance_passed);
    assert!(report.optimization.parameter_at_bound);
}

#[test]
fn huber_limits_fit_outlier_effect_on_held_out_trajectories() {
    let base = Config::default();
    let (mut data, _) = synthetic_example(&base).unwrap();
    data.shots[0].observations[9].position_m.z += 1.0;
    let ordinary = calibrate(&base, &data, &Options::default()).unwrap();
    let robust = calibrate(
        &base,
        &data,
        &Options {
            loss: Loss::Huber,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(
        robust.validation_after.rmse_position_m < ordinary.validation_after.rmse_position_m * 0.2
    );
    assert_eq!(robust.residuals.len(), 60); // No sample is silently removed.
}

#[test]
fn rejects_invalid_and_leaking_dataset_contracts() {
    let base = Config::default();
    let (data, _) = synthetic_example(&base).unwrap();
    let mut bad = data.clone();
    bad.shots[4].id = bad.shots[0].id.clone();
    assert!(bad.validate(&base).is_err());
    let mut bad = data.clone();
    bad.shots[0].observations[0].sigma_m = 0.0;
    assert!(bad.validate(&base).is_err());
    let mut bad = data.clone();
    bad.shots[0].observations[1].time_s = 0.001;
    assert!(bad.validate(&base).is_err());
    let mut bad = data.clone();
    bad.shots.retain(|s| s.split == Split::Fit);
    assert!(bad.validate(&base).is_err());
    let mut bad = data.clone();
    for shot in &mut bad.shots {
        shot.measured_volume_ml = None;
    }
    bad.shots[0].measured_volume_ml = Some(18.0);
    assert!(bad.validate(&base).is_err());
    let mut bad = data.clone();
    bad.shots[0].aim = Vec3::ZERO;
    assert!(bad.validate(&base).is_err());
    let options = Options {
        speed_bounds_m_s: [20.0, 10.0],
        ..Options::default()
    };
    assert!(calibrate(&base, &data, &options).is_err());
    let short = calibrate(
        &base,
        &data,
        &Options {
            max_iterations: 1,
            ..Options::default()
        },
    )
    .unwrap();
    assert!(!short.optimization.converged);
    assert!(
        short
            .rejection_reasons
            .iter()
            .any(|r| r == "optimizer_not_converged")
    );
    let mut unresolved = base.clone();
    unresolved.fluid.shot_ml = 1e-6;
    unresolved.fluid.drag_coefficient = 100.0;
    unresolved.fluid.muzzle_speed_m_s = 1000.0;
    assert!(calibrate(&unresolved, &data, &Options::default()).is_err());
}

#[test]
fn adjusted_volume_requires_independent_validation() {
    let base = Config::default();
    let (mut data, _) = synthetic_example(&base).unwrap();
    let first = calibrate(&base, &data, &Options::default()).unwrap();
    for shot in data
        .shots
        .iter_mut()
        .filter(|s| s.split == Split::Validation)
    {
        shot.measured_volume_ml = Some(19.0);
    }
    let second = calibrate(&base, &data, &Options::default()).unwrap();
    assert_eq!(
        first.candidate_config.to_toml().unwrap(),
        second.candidate_config.to_toml().unwrap()
    );
    assert!(
        second
            .rejection_reasons
            .iter()
            .any(|r| r == "held_out_volume_rmse_above_limit")
    );
    for shot in data
        .shots
        .iter_mut()
        .filter(|s| s.split == Split::Validation)
    {
        shot.measured_volume_ml = None;
    }
    let missing = calibrate(&base, &data, &Options::default()).unwrap();
    assert!(
        missing
            .rejection_reasons
            .iter()
            .any(|r| r == "volume_validation_missing")
    );
}
