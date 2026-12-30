//! Opening molded to the terrain (family 57, 0.12.0).
use portal_core::{
    Command, Config, Simulation, Snapshot, State,
    math::Vec3,
    player::{MovementBlock, MovementInput, Player},
    scene::Surface,
};

fn config() -> Config {
    let mut c = Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
    c.portal.drape = true;
    c
}
fn opened_at(c: &mut Config, target: Vec3) -> Snapshot {
    c.world.aim = (target - c.world.emitter_m).normalized().unwrap();
    let mut sim = Simulation::new(c.clone()).unwrap();
    for i in 0..4000 {
        sim.step(if i == 0 { &[Command::Fire] } else { &[] });
        let s = sim.snapshot();
        if s.state == State::Stable {
            return s;
        }
        assert!(
            i < 10 || s.state != State::Idle,
            "the shot did not open: {:?}",
            s.last_impact
        );
    }
    panic!("portal failed to open");
}
fn walk(
    c: &Config,
    s: &Snapshot,
    p: &mut Player,
    seconds: f64,
) -> Vec<portal_core::player::Traversal> {
    let input = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let mut events = vec![];
    for _ in 0..(seconds / c.simulation.step_s).round() as usize {
        events.extend(p.step(c, s, input, c.simulation.step_s).unwrap());
    }
    events
}
/// Front face of `local_crate`: x ∈ [−1.7, −1.1], y ∈ [0, 0.8], z = 1.7.
const CRATE_FACE: Vec3 = Vec3::new(-1.4, 0.7, 1.7);

#[test]
fn a_shot_at_a_small_crate_opens_a_mark_that_folds_onto_the_floor() {
    let mut c = config();
    let s = opened_at(&mut c, CRATE_FACE);
    let impact = s.last_impact.unwrap();
    assert!(
        matches!(impact.surface, Surface::Obstacle { .. }),
        "{impact:?}"
    );
    let d = impact.drape.expect("molded mark");
    assert!(d.covers(&c, impact.position, -Vec3::Z, 1.0));
    // Larger than the crate face: it reaches over the top and onto the floor in front.
    assert!(
        (0..70).any(|k| {
            let z = 1.0 + 0.01 * f64::from(k);
            d.covers(&c, Vec3::new(-1.4, 0.0, z), Vec3::Y, 1.0)
        }),
        "no wet floor in front of the crate"
    );
    // The crate hides the floor right behind it.
    assert!(!d.covers(&c, Vec3::new(-1.4, 0.0, 2.6), Vec3::Y, 1.0));
    // The crate's back face does not look at the jet.
    assert!(!d.covers(&c, Vec3::new(-1.4, 0.4, 2.4), Vec3::Z, 1.0));
}

#[test]
fn a_grazing_shot_stretches_the_mark_along_the_shot_and_keeps_its_area() {
    let mut c = config();
    // Without the wall, so the far end of the stretched mark is not hidden behind it.
    c.world.wall_solid = false;
    let target = Vec3::new(0.0, 0.0, 3.2);
    let s = opened_at(&mut c, target);
    let impact = s.last_impact.unwrap();
    assert_eq!(impact.surface, Surface::Ground);
    let d = impact.drape.unwrap();
    assert!(d.incidence_cos < 0.5, "{d:?}");
    let [a, b] = d.semi_axes_m;
    let along = Vec3::new(d.direction.x, 0.0, d.direction.z)
        .normalized()
        .unwrap();
    let across = Vec3::Y.cross(along);
    let p = impact.position;
    // Across the shot the mark is `a` wide; along it, `b / cos θ`.
    assert!(d.covers(&c, p + across * (0.97 * a), Vec3::Y, 1.0));
    assert!(!d.covers(&c, p + across * (1.03 * a), Vec3::Y, 1.0));
    let reach = b / d.incidence_cos;
    assert!(reach > 2.0 * b);
    assert!(d.covers(&c, p + along * (0.97 * reach), Vec3::Y, 1.0));
    assert!(!d.covers(&c, p + along * (1.03 * reach), Vec3::Y, 1.0));
    let area = std::f64::consts::PI * a * reach;
    let expected = std::f64::consts::PI * c.portal.width_m * c.portal.height_m * 0.25;
    assert!((area - expected).abs() < 1e-9 * expected);
}

#[test]
fn the_body_crosses_the_crate_mark_and_returns_onto_the_terrain() {
    let mut c = config();
    let s = opened_at(&mut c, CRATE_FACE);
    let mut p = Player::new(&c).unwrap();
    p.feet_m = Vec3::new(-1.4, 0.0, 0.3);
    let go = walk(&c, &s, &mut p, 3.0);
    assert_eq!(go.len(), 1, "{p:?}");
    assert!(!go[0].from_exit);
    assert!(
        go[0].source_feet_m.z > 0.6 && go[0].source_feet_m.z < 1.75,
        "{:?}",
        go[0]
    );
    assert!(p.feet_m.z > 19.9, "{p:?}");
    assert!((go[0].velocity_before_m_s.length() - go[0].velocity_after_m_s.length()).abs() < 1e-9);
    // Turn around and walk back through the exit: out of the crate face, onto the floor.
    p.look(std::f64::consts::PI, 0.0);
    let input = MovementInput {
        forward: 1.0,
        ..Default::default()
    };
    let mut back = vec![];
    for _ in 0..(4.0 / c.simulation.step_s) as usize {
        back.extend(p.step(&c, &s, input, c.simulation.step_s).unwrap());
        if !back.is_empty() {
            break;
        }
    }
    assert_eq!(back.len(), 1, "{p:?}");
    assert!(back[0].from_exit);
    assert!(p.feet_m.z < 1.7 && p.feet_m.y >= -1e-9, "{p:?}");
    assert!(p.velocity_m_s.z < 0.0, "{p:?}");
}

#[test]
fn a_body_larger_than_the_mark_is_refused_as_too_large() {
    let mut c = config();
    c.portal.width_m = 0.3;
    c.portal.height_m = 0.6;
    c.portal.anchor_margin_m = 0.05;
    let s = opened_at(&mut c, CRATE_FACE);
    let mut p = Player::new(&c).unwrap();
    p.feet_m = Vec3::new(-1.4, 0.0, 0.3);
    let events = walk(&c, &s, &mut p, 3.0);
    assert!(events.is_empty(), "{events:?}");
    assert_eq!(p.blocked, Some(MovementBlock::BodyDoesNotFit), "{p:?}");
    assert!(p.feet_m.z < 1.7 - c.player.radius_m + 1e-6);
}

#[test]
fn a_floor_mark_swallows_the_body_and_the_flat_mode_is_unchanged() {
    let mut c = config();
    let target = Vec3::new(0.0, 0.0, 1.6);
    let s = opened_at(&mut c, target);
    let mut p = Player::new(&c).unwrap();
    let impact = s.last_impact.unwrap();
    p.feet_m = Vec3::new(impact.position.x, 0.0, impact.position.z);
    let fall = walk(&c, &s, &mut p, 0.0);
    assert!(fall.is_empty());
    let mut events = vec![];
    for _ in 0..(1.5 / c.simulation.step_s) as usize {
        events.extend(
            p.step(&c, &s, MovementInput::default(), c.simulation.step_s)
                .unwrap(),
        );
    }
    assert_eq!(events.len(), 1, "{p:?}");
    assert!(events[0].velocity_before_m_s.y < -3.0);
    assert!(events[0].velocity_after_m_s.z > 3.0, "{:?}", events[0]);
    assert!(p.feet_m.z > 20.0 && p.feet_m.y >= 0.0, "{p:?}");
    // Without `drape` the same crate shot is refused, as before.
    let mut flat = config();
    flat.portal.drape = false;
    flat.world.aim = (CRATE_FACE - flat.world.emitter_m).normalized().unwrap();
    let mut sim = Simulation::new(flat).unwrap();
    let mut missed = false;
    for i in 0..4000 {
        for e in sim.step(if i == 0 { &[Command::Fire] } else { &[] }) {
            use portal_core::{EventKind as K, domain::Reason::SurfaceTooSmall as Small};
            missed |= matches!(
                e.kind,
                K::ShotMissed { reason: Small } | K::CommandRejected { reason: Small }
            );
        }
    }
    assert!(missed);
}
