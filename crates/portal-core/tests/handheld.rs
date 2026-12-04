use portal_core::{
    Command, Config, EventKind, Simulation, State,
    domain::Reason,
    handheld::{self, DevicePose},
    math::Vec3,
    physics::ballistics::predict_wall_impact_at,
    propulsion::{self, PropulsionKind},
    scene::Surface,
};
fn handheld_config() -> Config {
    let mut c = Config::default();
    c.handheld.enabled = true;
    c
}
fn toward(from: Vec3, to: Vec3) -> DevicePose {
    DevicePose {
        emitter_m: from,
        sight: (to - from).normalized().unwrap(),
    }
}
fn rel(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance * b.abs(), "{a} != {b}");
}
#[test]
fn co2_vapor_pressure_matches_reference_saturation_points() {
    // NIST/Span-Wagner saturation pressures: 3.4851 MPa at 0 °C, 5.7291 MPa at 20 °C.
    rel(
        propulsion::co2_vapor_pressure_pa(273.15).unwrap(),
        3.4851e6,
        2e-3,
    );
    rel(
        propulsion::co2_vapor_pressure_pa(293.15).unwrap(),
        5.7291e6,
        2e-3,
    );
    assert!(propulsion::co2_vapor_pressure_pa(310.0).is_none());
    assert!(propulsion::co2_vapor_pressure_pa(200.0).is_none());
}
#[test]
fn regulated_co2_shot_follows_bernoulli_and_consumes_gas() {
    let mut c = Config::default();
    c.propulsion.kind = PropulsionKind::Co2;
    let shot = propulsion::plan_shot(&c, 0.012).unwrap();
    // Δp = 1 MPa gauge; v = Cd·sqrt(2Δp/ρ) = 0.95·sqrt(2e6/1200).
    rel(
        shot.muzzle_speed_m_s,
        0.95 * (2e6_f64 / 1200.0).sqrt(),
        1e-12,
    );
    rel(shot.input_work_j, 15.0, 1e-12);
    rel(shot.kinetic_j / shot.input_work_j, 0.95 * 0.95, 1e-12);
    rel(shot.drive_pressure_pa, 101325.0 + 1e6, 1e-12);
    // Ideal gas mass filling dose + dead volume at the drive pressure.
    rel(
        shot.gas_used_kg,
        1_101_325.0 * 17e-6 / (propulsion::R_CO2_J_KG_K * 293.15),
        1e-12,
    );
    let shots = shot.propellant_shots.unwrap();
    assert!((30..=36).contains(&shots), "{shots} shots");
    // Without liquid reserve the cartridge falls below the regulator, then empties.
    let low = propulsion::plan_shot(&c, 0.0002).unwrap();
    assert!(low.drive_pressure_pa < 101325.0 + 1e6);
    assert!(low.muzzle_speed_m_s < shot.muzzle_speed_m_s);
    assert!(propulsion::plan_shot(&c, 1e-6).is_err());
}
#[test]
fn spring_shot_converts_stored_energy_with_configured_efficiency() {
    let mut c = Config::default();
    c.propulsion.kind = PropulsionKind::Spring;
    let shot = propulsion::plan_shot(&c, 0.0).unwrap();
    // E = k x²/2 = 28.8 J; half reaches 18 g of fluid: v = sqrt(2·14.4/0.018) = 40 m/s.
    rel(shot.input_work_j, 28.8, 1e-12);
    rel(shot.muzzle_speed_m_s, 40.0, 1e-12);
    rel(shot.recoil_impulse_n_s, 0.72, 1e-12);
    rel(shot.recoil_speed_m_s, 0.6, 1e-12);
    assert!(shot.propellant_shots.is_none());
}
#[test]
fn co2_simulation_debits_gas_and_rejects_an_empty_cartridge() {
    let mut c = Config::default();
    c.propulsion.kind = PropulsionKind::Co2;
    c.propulsion.cartridge_g = 0.5;
    c.fluid.capsule_ml = 120.0;
    // Short portal cycles, so several shots fit in the loop.
    c.portal.stability_s = 0.1;
    let mut sim = Simulation::new(c.clone()).unwrap();
    let speed = sim.snapshot().muzzle_speed_m_s;
    // 0.5 g holds no liquid reserve: the vapor equalizes below the regulator set point.
    rel(
        speed,
        propulsion::plan_shot(&c, 0.5e-3).unwrap().muzzle_speed_m_s,
        1e-12,
    );
    assert!(speed < 0.95 * (2e6_f64 / 1200.0).sqrt());
    assert_eq!(sim.config().fluid.muzzle_speed_m_s, speed);
    let mut used = 0;
    let mut rejected = false;
    for _ in 0..20000 {
        let fire = sim.snapshot().state == State::Idle;
        for e in sim.step(if fire { &[Command::Fire] } else { &[] }) {
            match e.kind {
                EventKind::PropellantUsed { gas_used_kg, .. } => {
                    assert!(gas_used_kg > 0.0);
                    used += 1;
                }
                EventKind::CommandRejected {
                    reason: Reason::PropellantDepleted,
                } => rejected = true,
                _ => {}
            }
        }
        if rejected {
            break;
        }
    }
    assert!(used >= 1, "at least one shot from 0.5 g");
    assert!(rejected, "an empty cartridge must refuse to fire");
    assert!(sim.snapshot().propellant_kg < 0.5e-3);
}
#[test]
fn grip_offset_places_the_muzzle_right_low_and_ahead_of_the_eyes() {
    let c = handheld_config();
    let eye = Vec3::new(0.0, 1.62, 0.0);
    let pose = handheld::grip_pose(&c, eye, Vec3::Z, Vec3::Y).unwrap();
    assert!((pose.emitter_m - Vec3::new(0.10, 1.48, 0.62)).length() < 1e-12);
    // The sight converges on the crosshair point of the wall at z=4: no parallax.
    let crosshair = Vec3::new(0.0, 1.62, 4.0);
    let along = (crosshair - pose.emitter_m).normalized().unwrap();
    assert!((pose.sight - along).length() < 1e-12);
    // Looking along +X, the player's right is -Z; with nothing solid the sight is parallel.
    let side = handheld::grip_pose(&c, eye, Vec3::new(1.0, 0.0, 0.0), Vec3::Y).unwrap();
    assert!((side.emitter_m.z + 0.10).abs() < 1e-12);
    assert_eq!(side.sight, Vec3::new(1.0, 0.0, 0.0));
}
#[test]
fn fire_solution_lands_on_the_sighted_point_with_drop_and_crosswind() {
    for wind in [Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0)] {
        let mut c = handheld_config();
        c.earth.wind_m_s = wind;
        let target = Vec3::new(0.3, 1.6, 4.0);
        let pose = toward(Vec3::new(0.0, 1.3, 0.0), target);
        let solution = handheld::solve(&c, pose, 0, 0.0).unwrap();
        assert!(solution.converged, "{solution:?}");
        assert!(solution.miss_m <= c.handheld.tolerance_m);
        assert!(solution.elevation_rad > 0.0, "gravity requires lift");
        if wind.x > 0.0 {
            assert!(solution.azimuth_rad < 0.0, "aim upwind of +X wind");
        }
        // Independent check with the full scene prediction used by firing::assess.
        let mut posed = c.clone();
        posed.world.emitter_m = pose.emitter_m;
        let (_, body) =
            predict_wall_impact_at(&posed, solution.launch_direction, 40.0, 0.0).unwrap();
        assert!((body.position - target).length() < 3e-3, "{body:?}");
    }
}
#[test]
fn aimed_simulation_opens_the_portal_at_the_sighted_point() {
    let c = handheld_config();
    let mut sim = Simulation::new(c).unwrap();
    let from = Vec3::new(0.2, 1.4, 0.4);
    let target = Vec3::new(-0.4, 1.5, 4.0);
    let events = sim.step(&[Command::Aim {
        emitter_m: from,
        sight: target - from,
    }]);
    assert!(events.is_empty(), "{events:?}");
    let s = sim.snapshot();
    assert_eq!(s.device.emitter_m, from);
    let solution = s.fire_solution.clone().unwrap();
    assert!(solution.converged);
    assert_eq!(s.launch_direction, solution.launch_direction);
    let scan = s.scan.unwrap();
    assert_eq!(scan.zones.len(), 16);
    assert!(scan.uniform_target_wall && scan.portal_fits);
    // Default profile: aperture 0.9 × 1.9 m at 1.5 m height cannot hold a standing body.
    assert!(!scan.body_fits);
    let mut impact = None;
    for tick in 0..2000 {
        for e in sim.step(if tick == 0 { &[Command::Fire] } else { &[] }) {
            if let EventKind::Impact { position, .. } = e.kind {
                impact = Some(position);
            }
        }
    }
    let impact = impact.expect("impact on the wall");
    assert!((impact - target).length() < 3e-3, "{impact:?}");
    assert!(matches!(
        sim.snapshot().state,
        State::Opening | State::Stable
    ));
}
#[test]
fn invalid_or_non_portal_aims_are_reported_not_corrected() {
    let c = handheld_config();
    let mut sim = Simulation::new(c.clone()).unwrap();
    let events = sim.step(&[Command::Aim {
        emitter_m: Vec3::new(0.0, -0.1, 0.0),
        sight: Vec3::Z,
    }]);
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::CommandRejected {
            reason: Reason::InvalidAim
        }
    )));
    let ground = toward(Vec3::new(0.0, 1.3, 0.0), Vec3::new(0.0, 0.0, 2.0));
    let hit = handheld::sighted(&c, ground).unwrap();
    assert_eq!(hit.surface, Surface::Ground);
    assert!(handheld::solve(&c, ground, 0, 0.0).is_none());
    let scan = handheld::scan(&c, ground, 0);
    assert!(!scan.uniform_target_wall && !scan.portal_fits);
    assert!(scan.nearest_m.unwrap() < hit.distance_m + 1e-9);
    // Near the wall edge the sight is solid, but the aperture would not fit.
    let edge = toward(Vec3::new(0.0, 1.3, 0.0), Vec3::new(1.8, 1.5, 4.0));
    assert!(!handheld::scan(&c, edge, 0).portal_fits);
}
#[test]
fn static_profiles_keep_configured_emitter_aim_and_speed() {
    let mut c = Config::default();
    c.world.aim = Vec3::new(0.0, 0.1, 1.0);
    let s = Simulation::new(c.clone()).unwrap().snapshot();
    assert_eq!(s.device.emitter_m, c.world.emitter_m);
    assert_eq!(s.launch_direction, c.world.aim);
    assert_eq!(s.muzzle_speed_m_s, c.fluid.muzzle_speed_m_s);
    assert!(s.fire_solution.is_none() && s.scan.is_none());
}
#[test]
fn navigation_reports_distance_and_signed_bearing_to_the_exit() {
    let c = Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
    let pose = DevicePose {
        emitter_m: Vec3::new(0.0, 1.3, 0.0),
        sight: Vec3::Z,
    };
    let beta = handheld::navigation(&c, pose, 1).unwrap();
    assert_eq!(beta.name, "BETA");
    let exit = portal_core::network::exit(&c, 1).center_m;
    rel(beta.distance_m, (exit - pose.emitter_m).length(), 1e-12);
    // BETA at +X is to the right of a +Z sight: 45° for x=z=12.
    rel(beta.bearing_rad, std::f64::consts::FRAC_PI_4, 1e-9);
}
#[test]
fn eye_level_aim_is_levelled_to_the_exit_and_the_body_crosses_from_the_hand() {
    use portal_core::player::{MovementInput, Player};
    let c = Config::from_toml(include_str!("../../../config/handheld/co2.toml")).unwrap();
    let mut sim = Simulation::new(c.clone()).unwrap();
    let mut player = Player::new(&c).unwrap();
    let eye = player.camera(&c);
    let pose = handheld::grip_pose(&c, eye.position_m, eye.forward, eye.up).unwrap();
    sim.step(&[Command::Aim {
        emitter_m: pose.emitter_m,
        sight: pose.sight,
    }]);
    let s = sim.snapshot();
    let solution = s.fire_solution.clone().unwrap();
    let exit_y = portal_core::network::exit(&c, 0).center_m.y;
    assert!(solution.levelled && solution.converged);
    assert!((solution.target_m.y - exit_y).abs() < 1e-12);
    assert!(
        (solution.sighted_m.y - eye.position_m.y).abs() < 1e-9,
        "crosshair at eye level"
    );
    assert!(
        solution.elevation_rad < 0.0,
        "levelling lowers the shot below the sight"
    );
    let scan = s.scan.unwrap();
    assert!(scan.portal_fits && scan.body_fits);
    let mut impact = None;
    let mut crossed = 0;
    for tick in 0..40000 {
        let events = sim.step(if tick == 0 { &[Command::Fire] } else { &[] });
        for e in &events {
            assert!(
                !matches!(
                    e.kind,
                    EventKind::CommandRejected { .. } | EventKind::ShotMissed { .. }
                ),
                "{e:?}"
            );
            if let EventKind::Impact { position, .. } = e.kind {
                impact = Some(position);
            }
        }
        let s = sim.snapshot();
        if s.state == State::Stable {
            let input = MovementInput {
                forward: 1.0,
                ..MovementInput::default()
            };
            crossed += player
                .step(&c, &s, input, c.simulation.step_s)
                .unwrap()
                .len();
            if crossed > 0 {
                break;
            }
        }
    }
    let impact = impact.expect("portal opened");
    assert!((impact - solution.target_m).length() < 3e-3, "{impact:?}");
    assert_eq!(crossed, 1, "walked through the portal opened from the hand");
    assert!(
        player.feet_m.z > 15.0,
        "arrived at the remote anchor: {:?}",
        player.feet_m
    );
}
