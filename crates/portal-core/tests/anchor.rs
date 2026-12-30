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
    let mut c = Config::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    // These tests cover the flat opening (families 52 and 55); the molded mark is in drape.rs.
    c.portal.drape = false;
    c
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

// Portal on any face (`portal.surfaces = "any"`, project rule).
use portal_core::{opening, opening::PortalSurfaces, scene::Surface};

#[test]
fn by_default_only_the_target_wall_accepts_an_opening() {
    let c = Config::default();
    assert_eq!(c.portal.surfaces, PortalSurfaces::TargetWall);
    let p = Vec3::new(0.0, 0.0, 2.0);
    assert!(opening::opening(&c, Surface::Ground, p, Vec3::Z).is_none());
    assert!(!opening::accepts(&c, Surface::Obstacle { index: 0 }));
    assert!(!opening::accepts(&c, Surface::OutsideWall));
    assert_eq!(co2().portal.surfaces, PortalSurfaces::Any);
}
#[test]
fn on_the_ground_the_long_axis_follows_the_shot_and_slides_clear_of_solids() {
    let c = co2();
    let heading = Vec3::new(1.0, -0.4, 1.0);
    let open = |p: Vec3| opening::opening(&c, Surface::Ground, p, heading);
    let o = open(Vec3::new(0.0, 0.0, 1.0)).unwrap();
    assert_eq!(o.normal, Vec3::Y);
    let flat = Vec3::new(1.0, 0.0, 1.0).normalized().unwrap();
    assert!((o.up - flat).length() < 1e-12, "{o:?}");
    assert_eq!(o.center_m, Vec3::new(0.0, 0.0, 1.0));
    // Near the wall base (z = 4) the ellipse slides back, keeping the mark inside it.
    let heading = Vec3::Z;
    let mark = Vec3::new(0.0, 0.0, 3.0);
    let o = opening::opening(&c, Surface::Ground, mark, heading).unwrap();
    assert!(
        o.center_m.z <= 4.0 - 1.4 + 1e-9 && o.center_m.z > 2.5,
        "{o:?}"
    );
    let d = o.center_m - mark;
    assert!((d.z / 1.3).powi(2) + (d.x / 0.6).powi(2) <= 1.0);
    // Too deep under the wall or a box, it does not fit at all.
    assert!(opening::opening(&c, Surface::Ground, Vec3::new(0.0, 0.0, 3.95), heading).is_none());
}
#[test]
fn box_faces_take_the_face_normal_and_refuse_openings_larger_than_the_face() {
    let mut c = co2();
    c.world.obstacles.push(portal_core::scene::SolidBox {
        id: "slab".into(),
        min_m: Vec3::new(-3.0, 0.0, 6.0),
        max_m: Vec3::new(3.0, 4.0, 6.5),
    });
    let index = c.world.obstacles.len() - 1;
    let face = Surface::Obstacle { index };
    let o = opening::opening(&c, face, Vec3::new(2.5, 1.5, 6.0), Vec3::Z).unwrap();
    assert_eq!((o.normal, o.up), (-Vec3::Z, Vec3::Y));
    // 6 m wide face: slides 0.2 m inward so the 0.7 m half width stays on it.
    assert!(
        (o.center_m - Vec3::new(2.3, 1.5, 6.0)).length() < 1e-9,
        "{o:?}"
    );
    // The 0.5 m thick top does not hold a 1.4 m wide opening.
    assert!(opening::opening(&c, face, Vec3::new(0.0, 4.0, 6.2), Vec3::Z).is_none());
}
#[test]
fn a_shot_into_the_floor_opens_a_portal_there() {
    let mut c = co2();
    c.network.enabled = false;
    c.player.enabled = false;
    c.device.initial_energy_j = c.device.fire_threshold_j;
    let mut sim = Simulation::new(c).unwrap();
    let from = Vec3::new(0.2, 1.4, 0.4);
    let mark = Vec3::new(0.2, 0.0, 2.2);
    sim.step(&[Command::Aim {
        emitter_m: from,
        sight: mark - from,
    }]);
    let scan = sim.snapshot().scan.unwrap();
    assert!(scan.portal_fits, "{scan:?}");
    let mut surface = None;
    for tick in 0..2000 {
        for e in sim.step(if tick == 0 { &[Command::Fire] } else { &[] }) {
            match e.kind {
                EventKind::Impact { surface: s, .. } => surface = Some(s),
                EventKind::ShotMissed { reason } => panic!("missed: {reason:?}"),
                _ => {}
            }
        }
    }
    assert_eq!(surface, Some(Surface::Ground));
    let s = sim.snapshot();
    assert!(matches!(s.state, State::Opening | State::Stable));
    let impact = s.last_impact.unwrap();
    assert!(
        (impact.position - mark).length() < 0.05,
        "{:?}",
        impact.position
    );
    assert_eq!(impact.opening_normal, Vec3::Y);
}
