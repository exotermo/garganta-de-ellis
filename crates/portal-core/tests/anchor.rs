//! Opening anchored at the fluid mark near wall edges (`portal.slide_to_fit`, project rule).
use portal_core::{
    Command, Config, EventKind, Simulation, State, domain::Reason, math::Vec3,
    physics::ballistics::Wall,
};

fn co2() -> Config {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/handheld/co2.toml"
    );
    Config::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap()
}
#[test]
fn near_an_edge_the_opening_slides_in_and_keeps_the_mark_inside() {
    let c = co2();
    assert!(c.portal.slide_to_fit);
    let wall = Wall::from_config(&c);
    // Wall 4.0 × 3.6 m centered at (0, 1.5, 4); opening 1.4 × 2.8 m.
    let mark = Vec3::new(1.7, 1.25, 4.0);
    assert!(
        !wall.fits(mark, 0.7, 1.4),
        "centered on the mark it would cross the edge"
    );
    let center = wall.opening_center(&c, mark).unwrap();
    assert!(
        (center - Vec3::new(1.3, 1.25, 4.0)).length() < 1e-12,
        "{center:?}"
    );
    assert!(wall.fits(center, 0.7, 1.4));
    // Mark offset 0.4 m inside an ellipse with half axes reduced to 0.6 × 1.3 m.
    let (dx, dy) = ((mark - center).x / 0.6, (mark - center).y / 1.3);
    assert!(dx * dx + dy * dy <= 1.0);
    // Already fitting: the opening stays centered on the mark.
    let inner = Vec3::new(0.2, 1.3, 4.0);
    assert_eq!(wall.opening_center(&c, inner), Some(inner));
}
#[test]
fn a_corner_mark_or_a_small_wall_still_blocks_and_the_rule_can_be_off() {
    let mut c = co2();
    let wall = Wall::from_config(&c);
    // Slide limits 1.3 m (x) and 0.4 m (y): the corner mark is 0.65 m and 1.35 m away,
    // outside the reduced ellipse.
    assert_eq!(wall.opening_center(&c, Vec3::new(1.95, 3.25, 4.0)), None);
    // A larger margin rejects the edge mark of the previous test.
    c.portal.anchor_margin_m = 0.35;
    assert_eq!(wall.opening_center(&c, Vec3::new(1.7, 1.25, 4.0)), None);
    c.portal.anchor_margin_m = 0.10;
    c.world.wall_width_m = 1.2;
    assert_eq!(
        Wall::from_config(&c).opening_center(&c, Vec3::new(0.0, 1.3, 4.0)),
        None
    );
    let mut c = co2();
    c.portal.slide_to_fit = false;
    assert_eq!(wall.opening_center(&c, Vec3::new(1.7, 1.25, 4.0)), None);
    assert!(c.validate().is_ok());
    c.portal.anchor_margin_m = 0.8;
    assert!(c.validate().is_err(), "margin above the half width");
}
#[test]
fn shot_near_the_edge_opens_an_adjusted_portal_instead_of_missing() {
    let mut c = co2();
    c.network.enabled = false;
    c.player.enabled = false;
    c.device.initial_energy_j = c.device.fire_threshold_j;
    let mut sim = Simulation::new(c).unwrap();
    let from = Vec3::new(0.2, 1.4, 0.4);
    let mark = Vec3::new(1.7, 1.3, 4.0);
    sim.step(&[Command::Aim {
        emitter_m: from,
        sight: mark - from,
    }]);
    let scan = sim.snapshot().scan.unwrap();
    assert!(scan.portal_fits && scan.portal_adjusted, "{scan:?}");
    let assessment = portal_core::firing::assess(sim.config(), 0.0).unwrap();
    assert!(
        !assessment.reasons.contains(&Reason::SurfaceTooSmall),
        "{:?}",
        assessment.reasons
    );
    let mut opening = None;
    for tick in 0..2000 {
        for e in sim.step(if tick == 0 { &[Command::Fire] } else { &[] }) {
            match e.kind {
                EventKind::Impact { opening_center, .. } => opening = Some(opening_center),
                EventKind::ShotMissed { reason } => panic!("missed: {reason:?}"),
                _ => {}
            }
        }
    }
    let s = sim.snapshot();
    assert!(
        matches!(s.state, State::Opening | State::Stable),
        "{:?}",
        s.state
    );
    let impact = s.last_impact.unwrap();
    assert!(
        (impact.position.x - 1.7).abs() < 0.01,
        "{:?}",
        impact.position
    );
    assert!((impact.opening_center_m.x - 1.3).abs() < 1e-9);
    assert_eq!(opening, Some(Some(impact.opening_center_m)));
}
