use portal_core::{
    Command, Config, Simulation, State,
    domain::{EventKind, Reason},
    environment::{AirDensityModel, Weather, saturation_pressure_pa},
    firing,
    math::Vec3,
    physics::ballistics::{Ballistics, Body, predict_wall_impact_at},
    scene::{self, SolidBox, Surface},
};

fn policy() -> Config {
    let mut c = Config::default();
    c.firing.enabled = true;
    c
}
fn obstacle() -> SolidBox {
    SolidBox {
        id: "barrier".into(),
        min_m: Vec3::new(-0.4, 0.0, 2.0),
        max_m: Vec3::new(0.4, 2.5, 2.001),
    }
}

#[test]
fn atmosphere_has_reference_value_and_pressure_temperature_humidity_response() {
    let mut c = Config::default();
    c.environment.air_density_model = AirDensityModel::MoistIdealGas;
    c.environment.temperature_c = 0.0;
    c.environment.relative_humidity = 0.0;
    assert!((saturation_pressure_pa(0.0) - 611.2).abs() < 1e-9);
    let cold = c.environment.density_kg_m3(0.0);
    let cold_flight = predict_wall_impact_at(&c, Vec3::Z, 40.0, 0.0).unwrap().0;
    assert!((cold - 1.2922836699440552).abs() < 1e-10);
    c.environment.temperature_c = 30.0;
    let warm = c.environment.density_kg_m3(0.0);
    assert!(predict_wall_impact_at(&c, Vec3::Z, 40.0, 0.0).unwrap().0 < cold_flight);
    assert!(warm < cold);
    c.environment.pressure_pa *= 0.5;
    assert!((c.environment.density_kg_m3(0.0) - warm * 0.5).abs() < 1e-12);
    c.environment.pressure_pa *= 2.0;
    c.environment.relative_humidity = 1.0;
    assert!(c.environment.density_kg_m3(0.0) < warm);
    c.environment.air_density_model = AirDensityModel::Fixed;
    assert_eq!(c.environment.density_kg_m3(1.225), 1.225);
}

#[test]
fn gusts_sample_rk_stages_converge_and_keep_launch_time_in_prediction_and_simulation() {
    let mut c = policy();
    c.environment.gust_amplitude_m_s = Vec3::new(8.0, 0.0, 0.0);
    c.environment.gust_period_s = 2.0;
    c.device.initial_energy_j = c.device.fire_threshold_j;
    let model = Ballistics::from_config(&c);
    assert!((model.wind_at(0.5).x - 8.0).abs() < 1e-12);
    assert!((model.wind_at(1.5).x + 8.0).abs() < 1e-12);
    let integrate = |n: u32| {
        let mut b = Body {
            position: c.world.emitter_m,
            velocity: Vec3::Z * 40.0,
        };
        let h = 0.25 / n as f64;
        for i in 0..n {
            b = model.advance_at(b, h, i as f64 * h);
        }
        b.position
    };
    let reference = integrate(2048);
    let coarse = (integrate(8) - reference).length();
    let fine = (integrate(16) - reference).length();
    assert!(fine < coarse / 10.0, "{coarse} {fine}");
    assert!(
        predict_wall_impact_at(&c, Vec3::Z, 40.0, 0.0)
            .unwrap()
            .1
            .position
            .x
            > 0.0
    );
    assert!(
        predict_wall_impact_at(&c, Vec3::Z, 40.0, 1.0)
            .unwrap()
            .1
            .position
            .x
            < 0.0
    );
    let mut sim = Simulation::new(c.clone()).unwrap();
    for _ in 0..73 {
        sim.step(&[]);
    }
    let launch = sim.snapshot().time_s;
    let (flight, predicted) = predict_wall_impact_at(&c, Vec3::Z, 40.0, launch).unwrap();
    sim.step(&[Command::Fire]);
    for _ in 0..240 {
        if sim.snapshot().last_impact.is_some() {
            break;
        }
        sim.step(&[]);
    }
    let actual = sim.snapshot().last_impact.unwrap();
    assert!((actual.flight_s - flight).abs() < 1e-8);
    assert!((actual.position - predicted.position).length() < 1e-7);
}

#[test]
fn nearest_solid_range_respects_finite_wall_boxes_ground_and_absence() {
    let mut c = policy();
    let range = |c: &Config| scene::range(c, c.world.emitter_m, c.world.aim);
    assert_eq!(range(&c).unwrap().distance_m, 4.0);
    c.world.obstacles.push(obstacle());
    let hit = range(&c).unwrap();
    assert_eq!(hit.surface, Surface::Obstacle { index: 0 });
    assert_eq!(hit.distance_m, 2.0);
    c.world.emitter_m.z = 2.0005;
    assert_eq!(range(&c).unwrap().distance_m, 0.0);
    c.world.obstacles.clear();
    c.world.emitter_m.z = 0.0;
    c.world.aim = Vec3::new(0.0, -1.0, 1.0);
    assert_eq!(range(&c).unwrap().surface, Surface::Ground);
    c.world.aim = Vec3::new(1.0, 0.0, 0.0);
    assert!(range(&c).is_none());
    c.world.aim = Vec3::Z;
    c.world.wall_width_m = 0.5;
    c.world.emitter_m.x = 1.0;
    assert!(range(&c).is_none());
    c.world.emitter_m.x = 0.0;
    c.world.wall_solid = false;
    assert!(range(&c).is_none());
}

#[test]
fn environmental_and_range_blocks_preserve_fluid_energy_and_state() {
    let mut cases = Vec::new();
    let mut c = policy();
    c.environment.temperature_c = 50.0;
    cases.push((c, Reason::TemperatureOutsideEnvelope));
    let mut c = policy();
    c.earth.wind_m_s = Vec3::new(16.0, 0.0, 0.0);
    cases.push((c, Reason::WindOutsideEnvelope));
    let mut c = policy();
    c.environment.precipitation_mm_h = 11.0;
    c.environment.weather = Weather::Rain;
    cases.push((c, Reason::PrecipitationOutsideEnvelope));
    let mut c = policy();
    c.environment.weather = Weather::Snow;
    cases.push((c, Reason::PrecipitationOutsideEnvelope));
    let mut c = policy();
    c.environment.visibility_m = 2.0;
    cases.push((c, Reason::VisibilityInsufficient));
    let mut c = policy();
    c.world.wall_center_m.z = 0.1;
    cases.push((c, Reason::TargetTooClose));
    let mut c = policy();
    c.world.wall_center_m.z = 31.0;
    cases.push((c, Reason::TargetTooFar));
    let mut c = policy();
    c.world.wall_solid = false;
    cases.push((c, Reason::NoSolidTarget));
    let mut c = policy();
    c.world.obstacles.push(obstacle());
    cases.push((c, Reason::TargetOccluded));
    let mut c = policy();
    c.world.wall_height_m = 0.4;
    c.world.wall_center_m.y = 1.3;
    cases.push((c, Reason::SurfaceTooSmall));
    let mut c = policy();
    c.fluid.muzzle_speed_m_s = 1.0;
    cases.push((c, Reason::PredictedMiss));
    let mut c = policy();
    c.world.obstacles.push(SolidBox {
        id: "below_aim".into(),
        min_m: Vec3::new(-0.4, 1.20, 2.0),
        max_m: Vec3::new(0.4, 1.29, 2.2),
    });
    assert_eq!(
        scene::range(&c, c.world.emitter_m, c.world.aim)
            .unwrap()
            .surface,
        Surface::TargetWall
    );
    cases.push((c, Reason::PredictedMiss));
    for (c, reason) in cases {
        let assessment = firing::assess(&c, 0.0).unwrap();
        assert!(!assessment.permitted);
        assert!(
            assessment.reasons.contains(&reason),
            "{:?}",
            assessment.reasons
        );
        let mut sim = Simulation::new(c).unwrap();
        let before = sim.snapshot();
        let events = sim.step(&[Command::Fire]);
        let after = sim.snapshot();
        assert_eq!(after.state, State::Idle);
        assert_eq!(after.energy_j, before.energy_j);
        assert_eq!(after.fluid_ml, before.fluid_ml);
        assert_eq!(after.shots_fired, 0);
        assert!(
            events
                .iter()
                .any(|e| matches!(e.kind,EventKind::CommandRejected{reason:r} if r==reason))
        );
    }
}

#[test]
fn charging_rechecks_changed_gust_phase_before_consuming_a_dose() {
    let mut c = policy();
    c.world.wall_width_m = 0.94;
    c.environment.gust_amplitude_m_s = Vec3::new(15.0, 0.0, 0.0);
    c.environment.gust_period_s = 8.0;
    assert!(firing::assess(&c, 0.0).unwrap().conditions_met);
    assert!(
        firing::assess(&c, 2.0)
            .unwrap()
            .reasons
            .contains(&Reason::SurfaceTooSmall)
    );
    let mut sim = Simulation::new(c).unwrap();
    sim.step(&[Command::Fire]);
    assert_eq!(sim.snapshot().state, State::Charging);
    for _ in 0..600 {
        sim.step(&[]);
    }
    let s = sim.snapshot();
    assert_eq!(s.state, State::Idle);
    assert_eq!(s.shots_fired, 0);
    assert!((s.fluid_ml - 120.0).abs() < 1e-9);
    assert_eq!(s.energy_j, 1e7);
    assert!(!s.last_fire_assessment.unwrap().permitted);
}

#[test]
fn thin_solid_blocks_a_fast_projectile_even_when_policy_is_disabled() {
    let mut c = Config::default();
    c.device.initial_energy_j = c.device.fire_threshold_j;
    c.fluid.muzzle_speed_m_s = 1000.0;
    c.world.obstacles.push(obstacle());
    assert!(predict_wall_impact_at(&c, Vec3::Z, 1000.0, 0.0).is_err());
    let mut sim = Simulation::new(c).unwrap();
    let events = sim.step(&[Command::Fire]);
    assert!(events.iter().any(|e|matches!(&e.kind,EventKind::ObstacleImpact{obstacle,position,..} if obstacle=="barrier" && (position.z-2.0).abs()<1e-7)));
    assert_eq!(sim.snapshot().state, State::Idle);
    assert_eq!(sim.snapshot().shots_fired, 1);
    assert!((sim.snapshot().fluid_ml - 105.0).abs() < 1e-9);
}

#[test]
fn validates_inputs_and_requires_launch_timestamps_for_gust_calibration() {
    let mut c = Config::default();
    c.environment.relative_humidity = 1.1;
    assert!(c.validate().is_err());
    c.environment.relative_humidity = 0.5;
    c.environment.temperature_c = f64::NAN;
    assert!(c.validate().is_err());
    c.environment.temperature_c = 20.0;
    c.environment.gust_amplitude_m_s = Vec3::new(1.0, 0.0, 0.0);
    c.environment.gust_period_s = 0.05;
    assert!(c.validate().is_err());
    c.environment.gust_period_s = 2.0;
    let (mut data, _) = portal_core::calibration::synthetic_example(&c).unwrap();
    data.shots[0].launch_time_s = None;
    assert!(data.validate(&c).is_err());
    data.shots[0].launch_time_s = Some(0.0);
    assert!(data.validate(&c).is_ok());
    c.world.obstacles.push(obstacle());
    c.world.obstacles[0].max_m.z = c.world.obstacles[0].min_m.z;
    assert!(c.validate().is_err());
    assert!(!Config::from_toml("").unwrap().firing.enabled); // Legacy configurations opt in explicitly.
}
