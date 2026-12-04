use portal_core::{
    Command, Config, Simulation, Snapshot, State,
    math::Vec3,
    network::Mouth,
    player::{MovementBlock, MovementInput, Player},
    scene::SolidBox,
};
fn config() -> Config {
    Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap()
}
fn opened(c: &Config) -> Snapshot {
    let mut sim = Simulation::new(c.clone()).unwrap();
    for i in 0..2400 {
        sim.step(if i == 0 { &[Command::Fire] } else { &[] });
        let s = sim.snapshot();
        if s.state == State::Stable {
            return s;
        }
    }
    panic!("portal failed to open");
}
fn walk(
    c: &Config,
    s: &Snapshot,
    p: &mut Player,
    input: MovementInput,
    seconds: f64,
) -> Vec<portal_core::player::Traversal> {
    let mut events = vec![];
    for _ in 0..(seconds / c.simulation.step_s).round() as usize {
        events.extend(p.step(c, s, input, c.simulation.step_s).unwrap());
    }
    events
}
#[test]
fn walking_running_diagonal_and_gravity_use_a_finite_human_body() {
    let c = config();
    let s = Simulation::new(c.clone()).unwrap().snapshot();
    let mut p = Player::new(&c).unwrap();
    walk(
        &c,
        &s,
        &mut p,
        MovementInput {
            forward: 1.0,
            right: 1.0,
            ..Default::default()
        },
        1.0,
    );
    assert!((p.velocity_m_s.length() - c.player.walk_speed_m_s).abs() < 0.001);
    assert!(p.feet_m.y >= 0.0 && p.feet_m.y < 0.002);
    assert!(p.camera(&c).position_m.y > 1.61);
    assert!(
        p.blocked.is_none(),
        "walking along the floor is not a blocked portal"
    );
    walk(
        &c,
        &s,
        &mut p,
        MovementInput {
            forward: 1.0,
            run: true,
            ..Default::default()
        },
        0.4,
    );
    assert!((Vec3::new(p.velocity_m_s.x, 0.0, p.velocity_m_s.z).length() - 3.0).abs() < 0.001);
    p.look(std::f64::consts::FRAC_PI_2, 99.0);
    assert!(p.forward.y < 1.0 && (p.forward.length() - 1.0).abs() < 1e-12);
}
#[test]
fn capsule_cannot_tunnel_through_a_thin_solid_at_large_supported_step() {
    let mut c = config();
    c.player.run_speed_m_s = 12.0;
    c.world.obstacles.push(SolidBox {
        id: "thin".into(),
        min_m: Vec3::new(-1.0, 0.0, 0.5),
        max_m: Vec3::new(1.0, 3.0, 0.501),
    });
    let s = Simulation::new(c.clone()).unwrap().snapshot();
    let mut p = Player::new(&c).unwrap();
    p.velocity_m_s = Vec3::Z * 12.0;
    for _ in 0..40 {
        p.step(
            &c,
            &s,
            MovementInput {
                forward: 1.0,
                run: true,
                ..Default::default()
            },
            0.05,
        )
        .unwrap();
    }
    assert!(p.feet_m.z <= 0.5 - c.player.radius_m + 0.001);
    assert_eq!(p.traversals, 0);
}
#[test]
fn jump_lands_and_crouching_cannot_stand_through_a_ceiling() {
    let mut c = config();
    let s = opened(&c);
    let mut p = Player::new(&c).unwrap();
    p.step(
        &c,
        &s,
        MovementInput {
            jump: true,
            ..Default::default()
        },
        c.simulation.step_s,
    )
    .unwrap();
    assert!(p.velocity_m_s.y > 3.0);
    walk(&c, &s, &mut p, MovementInput::default(), 1.0);
    assert!(p.grounded && p.feet_m.y < 0.002);
    p.step(
        &c,
        &s,
        MovementInput {
            crouch: true,
            ..Default::default()
        },
        c.simulation.step_s,
    )
    .unwrap();
    c.world.obstacles.push(SolidBox {
        id: "ceiling".into(),
        min_m: Vec3::new(-1.0, 1.2, -1.0),
        max_m: Vec3::new(1.0, 1.4, 0.5),
    });
    walk(&c, &s, &mut p, MovementInput::default(), 0.1);
    assert!(p.crouched);
    c.world.obstacles.pop();
    walk(&c, &s, &mut p, MovementInput::default(), 0.1);
    assert!(!p.crouched);
}
#[test]
fn crossing_maps_velocity_and_gaze_and_allows_a_return_without_duplicates() {
    let mut c = config();
    c.network.destinations[0].normal = Vec3::new(1.0, 0.0, 0.0);
    let s = opened(&c);
    let mut p = Player::new(&c).unwrap();
    let events = walk(
        &c,
        &s,
        &mut p,
        MovementInput {
            forward: 1.0,
            ..Default::default()
        },
        4.0,
    );
    assert_eq!(events.len(), 1, "{p:?}");
    assert!(!events[0].from_exit);
    assert!(p.feet_m.x > 0.3 && p.feet_m.z > 19.9);
    assert!(p.forward.x > 0.99999);
    assert!(
        (events[0].velocity_before_m_s.length() - events[0].velocity_after_m_s.length()).abs()
            < 1e-12
    );
    walk(&c, &s, &mut p, MovementInput::default(), 0.5);
    assert_eq!(p.traversals, 1);
    p.look(std::f64::consts::PI, 0.0);
    let back = walk(
        &c,
        &s,
        &mut p,
        MovementInput {
            forward: 1.0,
            ..Default::default()
        },
        2.0,
    );
    assert_eq!(back.len(), 1, "{p:?}");
    assert!(back[0].from_exit);
    assert!(p.feet_m.z < 4.0 && p.forward.z < -0.99999);
    assert_eq!(p.traversals, 2);
}
#[test]
fn inactive_small_blocked_and_tilted_portals_reject_the_whole_body() {
    for mode in 0..5 {
        let mut c = config();
        let mut s = opened(&c);
        match mode {
            0 => s.state = State::Opening,
            1 => {
                c.portal.width_m = 0.4;
            }
            2 => {
                c.world.obstacles.push(SolidBox {
                    id: "exit_blocker".into(),
                    min_m: Vec3::new(-0.5, 0.0, 19.8),
                    max_m: Vec3::new(0.5, 2.0, 20.5),
                });
            }
            3 => {
                let pair = s.portal_pair.as_mut().unwrap();
                pair.exit = Mouth::new(pair.exit.center_m, Vec3::Y, Vec3::Z);
            }
            _ => s.state = State::Collapsing,
        }
        let mut p = Player::new(&c).unwrap();
        walk(
            &c,
            &s,
            &mut p,
            MovementInput {
                forward: 1.0,
                run: true,
                ..Default::default()
            },
            3.0,
        );
        assert_eq!(p.traversals, 0, "mode {mode}: {p:?}");
        assert!(p.feet_m.z < 4.0 - c.player.radius_m + 0.001);
        assert_eq!(
            p.blocked,
            Some(match mode {
                1 => MovementBlock::BodyDoesNotFit,
                2 => MovementBlock::ExitBlocked,
                3 => MovementBlock::UnsupportedOrientation,
                _ => MovementBlock::PortalInactive,
            })
        );
    }
}
#[test]
fn closing_a_straddled_portal_ejects_to_a_free_side() {
    let c = config();
    let mut s = opened(&c);
    let mut p = Player::new(&c).unwrap();
    p.feet_m = Vec3::new(0.0, 0.0, 3.95);
    s.state = State::Collapsing;
    p.step(&c, &s, MovementInput::default(), c.simulation.step_s)
        .unwrap();
    assert!(p.feet_m.z < 4.0 - c.player.radius_m);
    assert_eq!(p.traversals, 0);
}
#[test]
fn portal_back_faces_block_approach_without_teleporting() {
    for destination in 0..2 {
        let mut c = config();
        c.network.destinations[0] = c.network.destinations[destination].clone();
        c.network.destinations[0].name = c.portal.destinations[0].clone();
        let s = opened(&c);
        let pair = s.portal_pair.as_ref().unwrap();
        for mouth in [pair.entry, pair.exit] {
            let mut p = Player::new(&c).unwrap();
            p.feet_m = Vec3::new(mouth.center_m.x, 0.0, mouth.center_m.z) - mouth.normal;
            p.forward = mouth.normal;
            let events = walk(
                &c,
                &s,
                &mut p,
                MovementInput {
                    forward: 1.0,
                    run: true,
                    ..Default::default()
                },
                2.0,
            );
            assert!(events.is_empty(), "back face teleported: {events:?}");
            assert_eq!(p.traversals, 0);
            assert_eq!(p.blocked, Some(MovementBlock::BackFace));
            assert!((p.feet_m - mouth.center_m).dot(mouth.normal) <= -c.player.radius_m);
        }
    }
}
#[test]
fn front_crossing_can_return_immediately_while_the_body_still_straddles_the_exit() {
    for destination in 0..2 {
        let mut c = config();
        c.network.destinations[0] = c.network.destinations[destination].clone();
        c.network.destinations[0].name = c.portal.destinations[0].clone();
        let s = opened(&c);
        let pair = s.portal_pair.as_ref().unwrap();
        let mut p = Player::new(&c).unwrap();
        let input = MovementInput {
            forward: 1.0,
            ..Default::default()
        };
        for _ in 0..1200 {
            if !p
                .step(&c, &s, input, c.simulation.step_s)
                .unwrap()
                .is_empty()
            {
                break;
            }
        }
        assert_eq!(p.traversals, 1);
        let distance = (p.feet_m - pair.exit.center_m).dot(pair.exit.normal);
        assert!(distance > 0.0 && distance < c.player.radius_m);
        // Reverse within the exit clearance, before moving a full body radius away.
        p.forward = -p.forward;
        p.velocity_m_s = Vec3::ZERO;
        let events = walk(&c, &s, &mut p, input, 0.5);
        assert_eq!(events.len(), 1, "{p:?}");
        assert!(events[0].from_exit);
        assert_eq!(p.traversals, 2);
        assert!((p.feet_m - pair.entry.center_m).dot(pair.entry.normal) > 0.0);
    }
}
#[test]
fn repeatable_movement_does_not_consume_fluid_or_energy_and_invalid_inputs_fail() {
    let c = config();
    let s = opened(&c);
    let before = serde_json::to_string(&s).unwrap();
    let mut a = Player::new(&c).unwrap();
    let mut b = a.clone();
    for _ in 0..1000 {
        let input = MovementInput {
            forward: 1.0,
            ..Default::default()
        };
        let ea = a.step(&c, &s, input, c.simulation.step_s).unwrap();
        let eb = b.step(&c, &s, input, c.simulation.step_s).unwrap();
        assert_eq!(
            serde_json::to_string(&ea).unwrap(),
            serde_json::to_string(&eb).unwrap()
        );
    }
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
    assert_eq!(before, serde_json::to_string(&s).unwrap());
    assert!(
        a.step(
            &c,
            &s,
            MovementInput {
                forward: f64::NAN,
                ..Default::default()
            },
            0.01
        )
        .is_err()
    );
    assert!(a.step(&c, &s, MovementInput::default(), 0.051).is_err());
    let mut invalid = c.clone();
    invalid.player.radius_m = 1.0;
    assert!(invalid.validate().is_err());
    invalid = c.clone();
    invalid.player.spawn_feet_m.y = -1.0;
    assert!(Player::new(&invalid).is_err());
}
