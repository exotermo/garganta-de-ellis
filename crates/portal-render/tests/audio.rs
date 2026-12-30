//! Procedural sound (family 56): spatialization, delay, durations, levels and determinism.
use portal_core::{Command, Config, Simulation, math::Vec3};
use portal_render::audio::*;

fn listener() -> Listener {
    Listener {
        position_m: Vec3::ZERO,
        forward: Vec3::Z,
        up: Vec3::Y,
    }
}
fn quiet(listener: Listener) -> Ambience {
    Ambience {
        listener,
        temperature_c: 20.0,
        wind_m_s: 0.0,
        gust: 0.0,
        rain_mm_h: 0.0,
        charge: None,
        hum: None,
        flight: None,
        ducked: false,
        room_tone: 0.0,
    }
}
fn co2() -> Config {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../config/handheld/co2.toml"
    );
    Config::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap()
}
/// Renders `seconds` after pushing `cues`; returns interleaved samples.
fn play(cues: &[Cue], ambience: Ambience, seconds: f64) -> Vec<f32> {
    let mut synth = Synth::new(SAMPLE_RATE, 1.0);
    synth.push(cues, ambience);
    let mut out = vec![0.0; (seconds * f64::from(SAMPLE_RATE)) as usize * 2];
    synth.render(&mut out);
    out
}
fn first_sound(out: &[f32], threshold: f32) -> Option<usize> {
    out.as_chunks::<2>()
        .0
        .iter()
        .position(|f| f[0].abs().max(f[1].abs()) > threshold)
}
fn rms(out: &[f32], from_s: f64, to_s: f64) -> f64 {
    let rate = f64::from(SAMPLE_RATE);
    let frames = out.as_chunks::<2>().0;
    let (a, b) = (
        (from_s * rate) as usize,
        ((to_s * rate) as usize).min(frames.len()),
    );
    let sum: f64 = frames[a..b]
        .iter()
        .map(|f| f64::from(f[0]).powi(2) + f64::from(f[1]).powi(2))
        .sum();
    (sum / (2.0 * (b - a) as f64)).sqrt()
}

#[test]
fn speed_of_sound_follows_the_air_temperature() {
    assert!((speed_of_sound(0.0) - 331.3).abs() < 1e-12);
    assert!((speed_of_sound(20.0) - 343.2146).abs() < 1e-3);
    assert!(speed_of_sound(-20.0) < speed_of_sound(35.0));
}
#[test]
fn equal_power_pan_inverse_distance_delay_and_air_low_pass() {
    let l = listener();
    let c = speed_of_sound(20.0);
    // Right of the listener (right = up × forward = −x for +z forward, +y up).
    let right = l.right();
    let s = spatial(&l, right * 2.0, c);
    assert!(
        s.left.abs() < 1e-12 && (s.right - 0.5).abs() < 1e-12,
        "{s:?}"
    );
    assert!((s.delay_s - 2.0 / c).abs() < 1e-15);
    // Straight ahead: equal gains, power g² preserved.
    let s = spatial(&l, Vec3::Z * 4.0, c);
    assert!((s.left - s.right).abs() < 1e-12);
    assert!((s.left.powi(2) + s.right.powi(2) - 0.25f64.powi(2)).abs() < 1e-12);
    // Inside the reference distance the level stays at 1.
    let s = spatial(&l, Vec3::Z * 0.5, c);
    assert!((s.left.powi(2) + s.right.powi(2) - 1.0).abs() < 1e-12);
    // Farther is duller.
    assert!(spatial(&l, Vec3::Z * 50.0, c).cutoff_hz < spatial(&l, Vec3::Z * 5.0, c).cutoff_hz);
    assert!((spatial(&l, Vec3::Z * 25.0, c).cutoff_hz - 8000.0).abs() < 1e-9);
}
#[test]
fn a_distant_impact_arrives_after_r_over_c_and_pans_to_its_side() {
    let l = listener();
    let r = 34.32146;
    let cue = Cue {
        sound: Sound::Thud { level: 1.0 },
        position_m: Some(l.right() * r),
        after_s: 0.0,
    };
    let out = play(&[cue], quiet(l), 0.3);
    let onset = first_sound(&out, 1e-6).unwrap();
    let expected = (r / speed_of_sound(20.0) * f64::from(SAMPLE_RATE)) as usize;
    assert!(onset.abs_diff(expected) <= 2, "{onset} vs {expected}");
    let frames = out.as_chunks::<2>().0;
    let (left, right): (f64, f64) = frames.iter().fold((0.0, 0.0), |(a, b), f| {
        (a + f64::from(f[0]).abs(), b + f64::from(f[1]).abs())
    });
    assert!(right > 1000.0 * left.max(1e-12), "{left} {right}");
}
#[test]
fn the_gas_hiss_lasts_the_discharge_plus_the_chamber_emptying() {
    let c = co2();
    let gas = 0.0006363388598392375;
    let d = hiss_duration(&c, gas);
    assert!((d - (0.012 + 0.06 + gas / 0.02)).abs() < 1e-15);
    assert!((d - 0.10381694299196188).abs() < 1e-12);
    let cue = Cue {
        sound: Sound::Hiss {
            duration_s: d,
            level: 1.0,
        },
        position_m: None,
        after_s: 0.0,
    };
    let out = play(&[cue], quiet(listener()), 0.6);
    let during = rms(&out, 0.01, d - 0.01);
    assert!(during > 0.05, "{during}");
    // 50 ms release: four time constants after the end it is ~2 % of the level.
    assert!(rms(&out, d + 0.2, 0.6) < during * 0.03);
}
#[test]
fn impact_level_scales_with_kinetic_energy_and_volume_scales_the_output() {
    let c = co2();
    // 30 ml × 1200 kg/m³ at 38.78 m/s ≈ 27 J: full level; half the speed, half the level.
    let v = 38.78358759406699;
    assert!(impact_level(&c, v) > 0.99);
    assert!((impact_level(&c, v / 2.0) - 0.5 * impact_level(&c, v)).abs() < 1e-3);
    // Jet whistle: d = 9.0594 mm (family 53), f = St v / d ≈ 856.2 Hz.
    let d = jet_diameter(&c, v);
    assert!((d * 1e3 - 9.059_434_170_977_88).abs() < 1e-9);
    assert!((STROUHAL * v / d - 856.2033094365023).abs() < 1e-9);
    let thud = |level: f64| Cue {
        sound: Sound::Thud { level },
        position_m: None,
        after_s: 0.0,
    };
    let loud = rms(&play(&[thud(1.0)], quiet(listener()), 0.3), 0.0, 0.1);
    let soft = rms(&play(&[thud(0.25)], quiet(listener()), 0.3), 0.0, 0.1);
    assert!(loud > 2.5 * soft, "{loud} {soft}");
    let mut muted = Synth::new(SAMPLE_RATE, 0.0);
    muted.push(&[thud(1.0)], quiet(listener()));
    let mut out = vec![0.0; 9600];
    muted.render(&mut out);
    assert!(out.iter().all(|&x| x == 0.0));
}
#[test]
fn ducking_lowers_the_master_gain_and_voices_end() {
    let hiss = Cue {
        sound: Sound::Hiss {
            duration_s: 2.0,
            level: 1.0,
        },
        position_m: None,
        after_s: 0.0,
    };
    let open = rms(&play(&[hiss], quiet(listener()), 2.0), 1.5, 1.9);
    let ducked = rms(
        &play(
            &[hiss],
            Ambience {
                ducked: true,
                ..quiet(listener())
            },
            2.0,
        ),
        1.5,
        1.9,
    );
    assert!(
        (ducked / open - DUCK_GAIN).abs() < 0.08,
        "{}",
        ducked / open
    );
    let mut synth = Synth::new(SAMPLE_RATE, 1.0);
    synth.push(&[hiss], quiet(listener()));
    let mut out = vec![0.0; SAMPLE_RATE as usize * 2 * 4];
    synth.render(&mut out);
    assert_eq!(synth.active_voices(), 0);
}
#[test]
fn a_co2_shot_sounds_at_the_trigger_then_at_the_impact_deterministically() {
    let mut c = co2();
    c.network.enabled = false;
    c.player.enabled = false;
    c.device.initial_energy_j = c.device.fire_threshold_j;
    let run = || {
        let mut sim = Simulation::new(c.clone()).unwrap();
        let mut director = Director::new();
        let mut synth = Synth::new(SAMPLE_RATE, 1.0);
        let listener = Listener {
            position_m: Vec3::new(0.0, 1.6, 0.0),
            forward: Vec3::Z,
            up: Vec3::Y,
        };
        let step = c.simulation.step_s;
        let per_step = (step * f64::from(SAMPLE_RATE)).round() as usize;
        let mut out = Vec::new();
        let mut kinds = Vec::new();
        for tick in 0..(1.5 / step) as usize {
            let events = sim.step(if tick == 0 { &[Command::Fire] } else { &[] });
            let s = sim.snapshot();
            let (cues, ambience) =
                director.observe(&c, &s, &events, listener, None, 0, false, step);
            kinds.extend(
                cues.iter()
                    .map(|q| (tick, std::mem::discriminant(&q.sound))),
            );
            synth.push(&cues, ambience);
            let mut chunk = vec![0.0; per_step * 2];
            synth.render(&mut chunk);
            out.extend(chunk);
        }
        (out, kinds, sim.snapshot())
    };
    let (out, kinds, s) = run();
    let has = |sound: Sound| kinds.iter().any(|k| k.1 == std::mem::discriminant(&sound));
    assert!(has(Sound::Trigger) && has(Sound::Valve) && has(Sound::Regulator));
    assert!(has(Sound::Hiss {
        duration_s: 0.0,
        level: 0.0
    }));
    assert!(has(Sound::Thud { level: 0.0 }) && has(Sound::Opening { duration_s: 0.0 }));
    assert!(rms(&out, 0.0, 0.08) > 0.03, "shot is audible");
    let impact = s.last_impact.unwrap();
    assert!(impact.flight_s > 0.05);
    // The thud starts at its impact tick plus the return path r/c to the listener.
    let thud = kinds
        .iter()
        .find(|k| k.1 == std::mem::discriminant(&Sound::Thud { level: 0.0 }))
        .unwrap()
        .0;
    let step = c.simulation.step_s;
    let arrival = (thud + 1) as f64 * step
        + (impact.position - Vec3::new(0.0, 1.6, 0.0)).length()
            / speed_of_sound(s.environment.temperature_c);
    assert!(
        rms(&out, arrival, arrival + 0.05) > 0.03,
        "impact is audible"
    );
    let (again, _, _) = run();
    assert_eq!(out, again, "same inputs give the same samples");
}
#[test]
fn wav_header_and_samples_are_16_bit_stereo_pcm() {
    let bytes = wav_bytes(&[0.0, 1.0, -1.0, 0.5], 48_000);
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..16], b"WAVEfmt ");
    assert_eq!(u16::from_le_bytes([bytes[22], bytes[23]]), 2);
    assert_eq!(
        u32::from_le_bytes([bytes[24], bytes[25], bytes[26], bytes[27]]),
        48_000
    );
    assert_eq!(
        u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]),
        8
    );
    assert_eq!(i16::from_le_bytes([bytes[46], bytes[47]]), 32767);
    assert_eq!(i16::from_le_bytes([bytes[48], bytes[49]]), -32767);
    assert_eq!(bytes.len(), 44 + 8);
}
