//! Several portals open at once (0.12.0): a new shot does not close the open ones.
use portal_core::{
    Command, Config, DomainEvent, EventKind, Simulation, State,
    domain::Reason,
    player::{MovementInput, Player},
};

fn config() -> Config {
    let mut c = Config::default();
    c.portal.opening_s = 0.2;
    c.portal.stability_s = 600.0;
    c.portal.collapse_s = 0.2;
    // Holding costs no energy unless a test sets it.
    c.device.drain_power_w = 0.0;
    c
}
/// Fire whenever the device is free; run `seconds` of simulation.
fn fire_at_will(sim: &mut Simulation, seconds: f64) -> Vec<DomainEvent> {
    let h = sim.config().simulation.step_s;
    let mut events = vec![];
    for _ in 0..(seconds / h).round() as usize {
        let free = matches!(sim.snapshot().state, State::Idle | State::Stable);
        events.extend(sim.step(if free { &[Command::Fire] } else { &[] }));
    }
    events
}
fn count(events: &[DomainEvent], f: impl Fn(&EventKind) -> bool) -> usize {
    events.iter().filter(|e| f(&e.kind)).count()
}

#[test]
fn shots_keep_opening_portals_until_the_fluid_runs_out() {
    let c = config();
    let shots = (c.fluid.capsule_ml / c.fluid.shot_ml).round() as usize;
    let mut sim = Simulation::new(c).unwrap();
    let events = fire_at_will(&mut sim, 40.0);
    let s = sim.snapshot();
    assert_eq!(s.shots_fired as usize, shots);
    assert_eq!(
        count(&events, |k| matches!(k, EventKind::PortalOpened { .. })),
        shots
    );
    assert_eq!(
        count(&events, |k| matches!(k, EventKind::PortalClosing { .. })),
        0
    );
    assert!(
        count(&events, |k| matches!(
            k,
            EventKind::CommandRejected {
                reason: Reason::Busy
            }
        )) == 0
    );
    assert!(events.iter().any(|e| matches!(
        e.kind,
        EventKind::CommandRejected {
            reason: Reason::InsufficientFluid
        }
    )));
    assert_eq!(s.portals.len(), shots);
    let mut ids: Vec<u64> = s.portals.iter().map(|p| p.id).collect();
    ids.dedup();
    assert_eq!(ids, (1..=shots as u64).collect::<Vec<_>>());
    assert!(s.portals.iter().all(|p| p.passable()));
    assert!(
        events
            .windows(2)
            .all(|w| w[0].sequence + 1 == w[1].sequence && w[0].time_s <= w[1].time_s + 1e-12)
    );
}

#[test]
fn past_the_limit_the_oldest_portal_collapses_first() {
    let mut c = config();
    c.portal.max_open = 2;
    let mut sim = Simulation::new(c).unwrap();
    let events = fire_at_will(&mut sim, 40.0);
    let closing: Vec<(u64, Reason)> = events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::PortalClosing { id, reason } => Some((id, reason)),
            _ => None,
        })
        .collect();
    let shots = sim.snapshot().shots_fired;
    assert_eq!(
        closing,
        (1..=shots - 2)
            .map(|id| (id, Reason::PortalLimit))
            .collect::<Vec<_>>()
    );
    let s = sim.snapshot();
    assert_eq!(s.portals.len(), 2);
    assert_eq!(
        s.portals.iter().map(|p| p.id).collect::<Vec<_>>(),
        vec![shots - 1, shots]
    );
}

#[test]
fn when_the_energy_runs_out_the_oldest_portal_closes_first() {
    let mut c = config();
    c.portal.max_open = 3;
    // Enough to hold the portals for a few seconds, not for the whole run.
    c.device.drain_power_w = 2.0e5;
    let mut sim = Simulation::new(c).unwrap();
    let events = fire_at_will(&mut sim, 6.0);
    assert!(sim.snapshot().portals.len() >= 2);
    let events = [events, fire_at_will(&mut sim, 60.0)].concat();
    let depleted: Vec<u64> = events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::PortalClosing {
                id,
                reason: Reason::EnergyDepleted,
            } => Some(id),
            _ => None,
        })
        .collect();
    assert!(!depleted.is_empty());
    let mut sorted = depleted.clone();
    sorted.sort_unstable();
    assert_eq!(depleted, sorted, "oldest first: {depleted:?}");
}

#[test]
fn cancel_closes_every_open_portal_and_replay_is_bit_identical() {
    let run = || {
        let mut sim = Simulation::new(config()).unwrap();
        let mut events = fire_at_will(&mut sim, 9.0);
        events.extend(sim.step(&[Command::Cancel]));
        for _ in 0..100 {
            events.extend(sim.step(&[]));
        }
        (events, sim.snapshot())
    };
    let (a, s) = run();
    let (b, _) = run();
    assert_eq!(
        serde_json::to_string(&a).unwrap(),
        serde_json::to_string(&b).unwrap()
    );
    assert!(s.portals.is_empty());
    assert!(count(&a, |k| matches!(k, EventKind::PortalOpened { .. })) >= 2);
    assert_eq!(
        count(&a, |k| matches!(k, EventKind::PortalOpened { .. })),
        count(&a, |k| matches!(
            k,
            EventKind::PortalClosed {
                reason: Reason::Cancelled,
                ..
            }
        ))
    );
    assert!(s.field_ledger.stored_j.abs() < 1e-6);
}

#[test]
fn an_open_portal_stays_crossable_while_the_next_shot_charges() {
    let c = Config::from_toml(include_str!("../../../config/network/traversal.toml")).unwrap();
    let mut sim = Simulation::new(c.clone()).unwrap();
    for i in 0..2400 {
        sim.step(if i == 0 { &[Command::Fire] } else { &[] });
        if sim.snapshot().state == State::Stable {
            break;
        }
    }
    sim.step(&[Command::Fire]);
    let s = sim.snapshot();
    assert!(matches!(
        s.state,
        State::Charging | State::Firing | State::InFlight
    ));
    assert!(s.portal_pair.is_none());
    assert_eq!(s.portals.len(), 1);
    assert!(s.portals[0].passable());
    let mut p = Player::new(&c).unwrap();
    let mut crossed = vec![];
    for _ in 0..(4.0 / c.simulation.step_s) as usize {
        let input = MovementInput {
            forward: 1.0,
            ..Default::default()
        };
        crossed.extend(p.step(&c, &s, input, c.simulation.step_s).unwrap());
    }
    assert_eq!(crossed.len(), 1, "{p:?}");
    assert_eq!(crossed[0].pair_id, 1);
}
