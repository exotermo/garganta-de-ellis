use portal_core::{
    Command, Config, EventKind, Simulation, State,
    domain::Reason,
    geodesy::{GeoPoint, WGS84_A_M},
    math::Vec3,
    network::{self, Mouth},
};
fn config() -> Config {
    Config::from_toml(include_str!("../../../config/network/demo.toml")).unwrap()
}
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8_f64.max(a.abs() * 1e-10), "{a} != {b}");
}
#[test]
fn wgs84_and_local_frame_match_known_axes_and_chord() {
    let o = GeoPoint::default();
    let equator = o.ecef();
    near(equator.x, WGS84_A_M);
    near(equator.y, 0.0);
    let p = GeoPoint {
        longitude_degrees: 90.0,
        ..o
    };
    let e = p.relative_to(o);
    near(e.x, WGS84_A_M);
    near(e.y, -WGS84_A_M);
    near(e.z, 0.0);
    near(
        GeoPoint {
            latitude_degrees: 90.0,
            ..o
        }
        .ecef()
        .z,
        6_356_752.314_245_179,
    );
    near(
        GeoPoint {
            longitude_degrees: 180.0,
            ..o
        }
        .relative_to(o)
        .length(),
        2.0 * WGS84_A_M,
    );
    near(
        GeoPoint {
            altitude_m: 100.0,
            ..o
        }
        .relative_to(o)
        .y,
        100.0,
    );
    assert!(
        GeoPoint {
            latitude_degrees: 91.0,
            ..o
        }
        .validate()
        .is_err()
    );
}
#[test]
fn paired_transform_is_reversible_preserves_lengths_and_handedness() {
    let a = Mouth::new(Vec3::new(1.0, 2.0, 3.0), -Vec3::Z, Vec3::Y);
    let b = Mouth::new(
        Vec3::new(80.0, 4.0, -9.0),
        Vec3::new(1.0, 0.3, 0.2),
        Vec3::Y,
    );
    for p in [Vec3::ZERO, Vec3::new(2.0, -5.0, 4.0), Vec3::Z] {
        assert!((b.map_point(a, a.map_point(b, p)) - p).length() < 1e-12);
        near(a.map_direction(b, p).length(), p.length());
    }
    let x = Vec3::new(1.0, 0.0, 0.0);
    let y = Vec3::Y;
    assert!(
        (a.map_direction(b, x).cross(a.map_direction(b, y)) - a.map_direction(b, x.cross(y)))
            .length()
            < 1e-12
    );
    assert!(a.map_direction(b, -a.normal).dot(b.normal) > 0.999999);
}
#[test]
fn budget_counts_both_phases_losses_and_full_hold_without_cancellation() {
    let c = config();
    let p = network::plan(&c, 0, 0.0);
    assert!(p.permitted);
    near(p.positive_phase_j + p.opposite_phase_j, p.deposited_field_j);
    near(p.gross_field_j, p.deposited_field_j + p.conversion_loss_j);
    near(
        p.required_charge_j,
        c.device
            .fire_threshold_j
            .max(p.shot_debit_j + p.opening_debit_j + p.full_hold_energy_j + p.reserve_j),
    );
    near(p.specific_field_j_per_kg, p.deposited_field_j / 0.018);
    assert!(network::plan(&c, 1, 0.0).separation_chord_m > 100.0);
    assert_eq!(
        network::plan(&c, 2, 0.0).reasons[0],
        Reason::DestinationUnconfirmed
    );
}
#[test]
fn rejected_plan_consumes_neither_dose_nor_storage() {
    for mode in 0..6 {
        let mut c = config();
        match mode {
            0 => c.network.destinations[0].anchor_confirmed = false,
            1 => c.network.destinations[0].clearance_width_m = 0.1,
            2 => c.network.energy.phase_error_rad = 0.5,
            3 => c.network.energy.field_base_j = c.device.capacity_j * 2.0,
            4 => c.network.energy.positive_phase_fraction = 0.9,
            _ => c.network.energy.minimum_specific_field_j_per_kg = 1e20,
        };
        let mut sim = Simulation::new(c).unwrap();
        let before = sim.snapshot();
        let events = sim.step(&[Command::Fire]);
        assert!(
            events
                .iter()
                .any(|e| matches!(e.kind, EventKind::CommandRejected { .. }))
        );
        let after = sim.snapshot();
        near(after.fluid_ml, before.fluid_ml);
        near(after.energy_j, before.energy_j);
        assert_eq!(after.state, State::Idle);
        assert!(after.portal_pair.is_none());
    }
}
#[test]
fn pair_lifecycle_charges_selected_budget_and_releases_field_on_close() {
    let mut c = config();
    c.portal.opening_s = 0.02;
    c.portal.stability_s = 0.05;
    c.portal.collapse_s = 0.02;
    c.device.initial_energy_j = 0.0;
    let budget = network::plan(&c, 0, 0.0);
    let mut sim = Simulation::new(c.clone()).unwrap();
    let mut events = sim.step(&[Command::Fire]);
    let mut linked = false;
    for _ in 0..2000 {
        let s = sim.snapshot();
        if let Some(pair) = s.portal_pair {
            linked = true;
            assert_eq!(pair.id, 1);
            assert_eq!(pair.destination, 0);
            near(pair.exit.center_m.z, 20.0);
            near(pair.aperture, s.aperture);
        }
        if s.state == State::Idle {
            break;
        }
        events.extend(sim.step(&[]));
    }
    let s = sim.snapshot();
    assert!(linked);
    assert_eq!(s.state, State::Idle);
    assert!(s.portal_pair.is_none());
    near(s.fluid_ml, c.fluid.capsule_ml - c.fluid.shot_ml);
    near(s.field_ledger.stored_j, 0.0);
    near(
        s.field_ledger.deposited_j,
        s.field_ledger.released_to_heat_j,
    );
    near(s.field_ledger.deposited_j, budget.deposited_field_j);
    let shot = events
        .iter()
        .find(|e| matches!(e.kind, EventKind::ShotFired { .. }))
        .unwrap();
    near(shot.time_s, budget.remaining_charge_s);
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::PortalPairLinked { .. }))
            .count(),
        1
    );
    assert_eq!(
        events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::FieldEnergized { .. }))
            .count(),
        1
    );
    near(
        s.energy_j,
        budget.required_charge_j
            - budget.shot_debit_j
            - budget.opening_debit_j
            - budget.maintenance_w * c.portal.stability_s,
    );
}
#[test]
fn invalid_catalog_coordinates_and_phase_settings_are_rejected() {
    let mut c = config();
    c.network.destinations[1].position_m = Vec3::Y;
    assert!(c.validate().is_err());
    let mut c = config();
    c.network.destinations[0].up = c.network.destinations[0].normal;
    assert!(c.validate().is_err());
    let mut c = config();
    c.network.destinations.pop();
    assert!(c.validate().is_err());
    let mut c = config();
    c.network.energy.delivery_efficiency = 0.0;
    assert!(c.validate().is_err());
}
