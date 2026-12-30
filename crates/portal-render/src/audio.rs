//! Procedural sound driven by the simulation (family 56). No device here: `Director` turns
//! snapshots and domain events into cues, `Synth` renders interleaved stereo samples. The
//! desktop feeds a sound card (cpal) or a WAV file with them.
//!
//! Spatialization is physical in form (equal-power pan, 1/r spreading, delay r/c with c
//! from the air temperature); the timbres are artistic, not recordings or measurements.
use portal_core::{
    Config, Snapshot, State,
    domain::{DomainEvent, EventKind},
    math::Vec3,
};
use std::f64::consts::{PI, TAU};

pub const SAMPLE_RATE: u32 = 48_000;
/// Distance of full level for the 1/r spreading law.
pub const REFERENCE_M: f64 = 1.0;
/// Distance low-pass: `f_c = CUTOFF_NEAR_HZ / (1 + r / CUTOFF_DISTANCE_M)` (artistic air loss).
pub const CUTOFF_NEAR_HZ: f64 = 16_000.0;
pub const CUTOFF_DISTANCE_M: f64 = 25.0;
/// Strouhal number of the jet whistle, `f = St v / d`.
pub const STROUHAL: f64 = 0.2;
/// Stride per step as a fraction of body height.
pub const STRIDE_PER_HEIGHT: f64 = 0.415;
/// Master gain while paused or unfocused.
pub const DUCK_GAIN: f64 = 0.25;

/// Speed of sound in dry air, `c = 331.3 √(1 + T/273.15)` m/s, T in °C.
pub fn speed_of_sound(temperature_c: f64) -> f64 {
    331.3 * (1.0 + temperature_c / 273.15).max(0.0).sqrt()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    pub position_m: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
}
impl Listener {
    pub fn right(&self) -> Vec3 {
        self.up
            .cross(self.forward)
            .normalized()
            .unwrap_or(Vec3::new(1.0, 0.0, 0.0))
    }
}

/// Gains, onset delay and distance low-pass of a point source.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spatial {
    pub left: f64,
    pub right: f64,
    pub delay_s: f64,
    pub cutoff_hz: f64,
}
impl Spatial {
    pub const HEAD: Self = Self {
        left: std::f64::consts::FRAC_1_SQRT_2,
        right: std::f64::consts::FRAC_1_SQRT_2,
        delay_s: 0.0,
        cutoff_hz: CUTOFF_NEAR_HZ,
    };
}
/// Equal-power pan by the lateral direction cosine `p = d̂·right`: `θ = (p+1)π/4`,
/// `L = g cos θ`, `R = g sin θ`, `g = r₀ / max(r, r₀)`; delay `r/c`.
pub fn spatial(listener: &Listener, source: Vec3, c_m_s: f64) -> Spatial {
    let d = source - listener.position_m;
    let r = d.length();
    let gain = REFERENCE_M / r.max(REFERENCE_M);
    let p = if r > 1e-9 {
        (d.dot(listener.right()) / r).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let theta = (p + 1.0) * PI / 4.0;
    Spatial {
        left: gain * theta.cos(),
        right: gain * theta.sin(),
        delay_s: r / c_m_s,
        cutoff_hz: CUTOFF_NEAR_HZ / (1.0 + r / CUTOFF_DISTANCE_M),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sound {
    /// Trigger pull.
    Trigger,
    /// Valve opening snap.
    Valve,
    /// Gas jet: lasts `duration_s`, `level` in [0, 1].
    Hiss {
        duration_s: f64,
        level: f64,
    },
    /// Regulator refilling the dose chamber after a CO₂ shot.
    Regulator,
    /// Spring release of the spring launcher.
    Spring,
    /// Display beeps; the second one is a fourth higher.
    Beep {
        frequency_hz: f64,
        count: u32,
    },
    /// Rejected command.
    Blocked,
    /// Liquid impact, `level` from the kinetic energy.
    Thud {
        level: f64,
    },
    /// Droplets thrown off at impact.
    Splash {
        grains: u32,
    },
    Opening {
        duration_s: f64,
    },
    Collapse {
        duration_s: f64,
    },
    Traversal,
    Footstep {
        level: f64,
    },
    Landing {
        level: f64,
    },
}
impl Sound {
    /// Length after the onset, s.
    pub fn duration_s(&self) -> f64 {
        match *self {
            Sound::Trigger => 0.012,
            Sound::Valve => 0.03,
            Sound::Hiss { duration_s, .. } => duration_s + 0.3,
            Sound::Regulator => 0.5,
            Sound::Spring => 0.25,
            Sound::Beep { count, .. } => 0.09 * f64::from(count.max(1)),
            Sound::Blocked => 0.3,
            Sound::Thud { .. } => 0.35,
            Sound::Splash { .. } => 0.3,
            Sound::Opening { duration_s } | Sound::Collapse { duration_s } => duration_s,
            Sound::Traversal => 0.5,
            Sound::Footstep { .. } => 0.08,
            Sound::Landing { .. } => 0.16,
        }
    }
}
/// A one-shot sound; `position_m` None plays at the listener (device in the hand, body).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cue {
    pub sound: Sound,
    pub position_m: Option<Vec3>,
    /// Extra onset delay, s (e.g. the regulator after the shot).
    pub after_s: f64,
}
impl Cue {
    fn at(sound: Sound, position_m: Option<Vec3>) -> Self {
        Self {
            sound,
            position_m,
            after_s: 0.0,
        }
    }
}
/// Continuous sound state, refreshed every observation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ambience {
    pub listener: Listener,
    pub temperature_c: f64,
    pub wind_m_s: f64,
    /// Gust depth in [0, 1]: `(upper bound − mean) / upper bound`.
    pub gust: f64,
    pub rain_mm_h: f64,
    /// Charge fraction while charging.
    pub charge: Option<f64>,
    /// Portal center and aperture while opening or open.
    pub hum: Option<(Vec3, f64)>,
    /// Liquid position and whistle frequency in flight.
    pub flight: Option<(Vec3, f64)>,
    /// Paused or unfocused: the master gain drops to `DUCK_GAIN`.
    pub ducked: bool,
    /// Level of the room tone bed in [0, 1].
    pub room_tone: f64,
}
/// The walking body, from the desktop player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyMotion {
    pub feet_m: Vec3,
    pub velocity_m_s: Vec3,
    pub grounded: bool,
    pub height_m: f64,
    /// Crossings since the last observation.
    pub traversals: u32,
}

/// Turns simulation state into cues. Keeps only edge-detection memory.
#[derive(Debug, Clone, Default)]
pub struct Director {
    ready: bool,
    walked_m: f64,
    airborne_vy: Option<f64>,
    splashed: u64,
    projectile: Option<Vec3>,
}
impl Director {
    pub fn new() -> Self {
        Self::default()
    }
    /// `splashed` is the liquid's running count of splashed parcels.
    #[allow(clippy::too_many_arguments)]
    pub fn observe(
        &mut self,
        c: &Config,
        s: &Snapshot,
        events: &[DomainEvent],
        listener: Listener,
        body: Option<BodyMotion>,
        splashed: u64,
        ducked: bool,
        dt_s: f64,
    ) -> (Vec<Cue>, Ambience) {
        let mut cues = Vec::new();
        let device = Some(s.device.emitter_m);
        let mut propelled = false;
        for e in events {
            if let EventKind::PropellantUsed { .. } = e.kind {
                propelled = true;
            }
        }
        for e in events {
            match &e.kind {
                EventKind::ShotFired { .. } => {
                    cues.push(Cue::at(Sound::Trigger, device));
                    cues.push(Cue::at(Sound::Valve, device));
                    if !propelled {
                        cues.push(Cue::at(
                            Sound::Hiss {
                                duration_s: hiss_duration(c, 0.0),
                                level: 0.5,
                            },
                            device,
                        ));
                    }
                }
                EventKind::PropellantUsed {
                    kinetic_j,
                    gas_used_kg,
                    ..
                } => {
                    if *gas_used_kg > 0.0 {
                        cues.push(Cue::at(
                            Sound::Hiss {
                                duration_s: hiss_duration(c, *gas_used_kg),
                                level: (kinetic_j / 27.0).sqrt().clamp(0.2, 1.0),
                            },
                            device,
                        ));
                        cues.push(Cue {
                            after_s: 0.12,
                            ..Cue::at(Sound::Regulator, device)
                        });
                    } else {
                        cues.push(Cue::at(Sound::Spring, device));
                    }
                }
                EventKind::Impact { position, .. } | EventKind::ObstacleImpact { position, .. } => {
                    cues.push(Cue::at(
                        Sound::Thud {
                            level: impact_level(c, s.muzzle_speed_m_s),
                        },
                        Some(*position),
                    ));
                }
                EventKind::ShotMissed { .. } => {
                    if let Some(p) = self.projectile {
                        cues.push(Cue::at(
                            Sound::Thud {
                                level: impact_level(c, s.muzzle_speed_m_s),
                            },
                            Some(p),
                        ));
                    }
                }
                EventKind::CommandRejected { .. } => cues.push(Cue::at(Sound::Blocked, None)),
                EventKind::StateChanged {
                    to: State::Opening, ..
                } => {
                    let center = s.last_impact.map(|i| i.opening_center_m);
                    cues.push(Cue::at(
                        Sound::Opening {
                            duration_s: c.portal.opening_s,
                        },
                        center,
                    ));
                }
                // Any portal, the newest or an earlier one, collapses at its own mouth.
                EventKind::PortalClosing { id, .. } => {
                    let center = s
                        .portals
                        .iter()
                        .find(|v| v.id == *id)
                        .map(|v| v.impact.opening_center_m);
                    cues.push(Cue::at(
                        Sound::Collapse {
                            duration_s: c.portal.collapse_s,
                        },
                        center,
                    ));
                }
                _ => {}
            }
        }
        let ready = s.state == State::Idle && s.fire_solution.as_ref().is_some_and(|f| f.converged);
        if ready && !self.ready {
            cues.push(Cue::at(
                Sound::Beep {
                    frequency_hz: 1200.0,
                    count: 2,
                },
                None,
            ));
        }
        self.ready = ready;
        if s.fluid_ml < c.fluid.shot_ml
            && events
                .iter()
                .any(|e| matches!(e.kind, EventKind::ShotFired { .. }))
        {
            cues.push(Cue {
                after_s: 0.3,
                ..Cue::at(
                    Sound::Beep {
                        frequency_hz: 500.0,
                        count: 3,
                    },
                    None,
                )
            });
        }
        if splashed > self.splashed {
            let grains = (splashed - self.splashed).min(64) as u32;
            let at = s.last_impact.map(|i| i.position).or(self.projectile);
            cues.push(Cue::at(Sound::Splash { grains }, at));
        }
        self.splashed = splashed;
        if let Some(b) = body {
            for _ in 0..b.traversals.min(2) {
                cues.push(Cue::at(Sound::Traversal, None));
            }
            let speed = Vec3::new(b.velocity_m_s.x, 0.0, b.velocity_m_s.z).length();
            if b.grounded {
                if let Some(vy) = self.airborne_vy.take()
                    && vy < -1.5
                {
                    cues.push(Cue::at(
                        Sound::Landing {
                            level: (-vy / 6.0).clamp(0.2, 1.0),
                        },
                        Some(b.feet_m),
                    ));
                    self.walked_m = 0.0;
                }
                if speed > 0.3 {
                    self.walked_m += speed * dt_s;
                    if self.walked_m >= STRIDE_PER_HEIGHT * b.height_m {
                        self.walked_m = 0.0;
                        cues.push(Cue::at(
                            Sound::Footstep {
                                level: (speed / 3.0).clamp(0.3, 1.0),
                            },
                            Some(b.feet_m),
                        ));
                    }
                }
            } else {
                self.airborne_vy = Some(b.velocity_m_s.y.min(self.airborne_vy.unwrap_or(0.0)));
            }
        }
        let flight = s.projectile.map(|p| {
            let d = jet_diameter(c, s.muzzle_speed_m_s);
            (p.position, STROUHAL * p.velocity.length() / d)
        });
        self.projectile = s
            .projectile
            .map(|p| p.position)
            .or(if s.state == State::InFlight {
                self.projectile
            } else {
                None
            });
        let env = &s.environment;
        let wind = env.wind_m_s.length();
        let ambience = Ambience {
            listener,
            temperature_c: env.temperature_c,
            wind_m_s: wind,
            gust: if env.wind_upper_bound_m_s > 1e-9 {
                ((env.wind_upper_bound_m_s - wind) / env.wind_upper_bound_m_s).clamp(0.0, 1.0)
            } else {
                0.0
            },
            rain_mm_h: env.precipitation_mm_h,
            charge: (s.state == State::Charging).then_some(s.charge_fraction),
            // The hum of the open portal nearest to the listener.
            hum: s
                .portals
                .iter()
                .map(|v| (v.impact.opening_center_m, v.aperture))
                .min_by(|a, b| {
                    let d = |p: Vec3| (p - listener.position_m).length();
                    d(a.0).total_cmp(&d(b.0))
                }),
            flight,
            ducked,
            room_tone: 1.0,
        };
        (cues, ambience)
    }
}
/// Jet diameter from the dose, the muzzle speed and the discharge time, `d = 2√(V/(π v t))`.
pub fn jet_diameter(c: &Config, muzzle_speed_m_s: f64) -> f64 {
    2.0 * (c.fluid.shot_ml * 1e-6 / (PI * muzzle_speed_m_s.max(1e-3) * c.render.liquid.discharge_s))
        .sqrt()
        .max(1e-4)
}
/// Gas jet length: the discharge plus the chamber emptying, `t = t_d + 0.06 + m_gas / 0.02`
/// (artistic: about 0.1 s for a 0.64 g CO₂ dose).
pub fn hiss_duration(c: &Config, gas_kg: f64) -> f64 {
    c.render.liquid.discharge_s + 0.06 + gas_kg / 0.02
}
/// Impact level `√(E/27 J)` from the dose's kinetic energy at the muzzle, clamped to [0.15, 1].
pub fn impact_level(c: &Config, muzzle_speed_m_s: f64) -> f64 {
    let m = c.fluid.shot_ml * 1e-6 * c.fluid.density_kg_m3;
    (0.5 * m * muzzle_speed_m_s.powi(2) / 27.0)
        .sqrt()
        .clamp(0.15, 1.0)
}

#[derive(Debug, Clone, Copy, Default)]
struct OnePole {
    y: f64,
}
impl OnePole {
    fn lowpass(&mut self, x: f64, cutoff_hz: f64, rate: f64) -> f64 {
        let a = 1.0 - (-TAU * cutoff_hz.min(rate * 0.45) / rate).exp();
        self.y += a * (x - self.y);
        self.y
    }
}
/// Chamberlin state-variable filter (stable for f_c below ~rate/6).
#[derive(Debug, Clone, Copy, Default)]
struct Svf {
    low: f64,
    band: f64,
}
impl Svf {
    fn bandpass(&mut self, x: f64, cutoff_hz: f64, damping: f64, rate: f64) -> f64 {
        let f = 2.0 * (PI * cutoff_hz.min(rate / 6.5) / rate).sin();
        self.low += f * self.band;
        let high = x - self.low - damping * self.band;
        self.band += f * high;
        self.band
    }
}
#[derive(Debug, Clone, Copy)]
struct Noise(u64);
impl Noise {
    fn next(&mut self) -> f64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        let x = self.0.wrapping_mul(0x2545_F491_4F6C_DD1D);
        (x >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0
    }
}

struct Voice {
    sound: Sound,
    /// Seconds since onset; negative while the propagation delay runs.
    t: f64,
    spatial: Spatial,
    noise: Noise,
    filter: Svf,
    tone: OnePole,
    air: OnePole,
    grains: Vec<f64>,
}
impl Voice {
    fn sample(&mut self, rate: f64) -> f64 {
        let t = self.t;
        let n = self.noise.next();
        let s = match self.sound {
            Sound::Trigger => {
                let e = (-t / 0.0015).exp();
                (0.6 * (TAU * 1800.0 * t).sin() + 0.4 * n) * e * 0.5
            }
            Sound::Valve => {
                let e = (-t / 0.004).exp();
                ((TAU * 2300.0 * t).sin() * 0.5 + (TAU * 3700.0 * t).sin() * 0.3 + n * 0.5)
                    * e
                    * 0.6
            }
            Sound::Hiss { duration_s, level } => {
                let attack = (t / 0.003).min(1.0);
                let release = if t > duration_s {
                    (-(t - duration_s) / 0.05).exp()
                } else {
                    1.0
                };
                let x = self.filter.bandpass(n, 4000.0, 0.9, rate);
                (x * 1.6 + n * 0.25) * attack * release * level * 0.7
            }
            Sound::Regulator => {
                let env = (PI * (t / 0.5).min(1.0)).sin();
                self.filter.bandpass(n, 6500.0, 0.5, rate) * env * 0.15
            }
            Sound::Spring => {
                let e = (-t / 0.05).exp();
                ((TAU * 180.0 * t).sin() + 0.4 * (TAU * 410.0 * t).sin()) * e * 0.4
                    + n * (-t / 0.004).exp() * 0.3
            }
            Sound::Beep {
                frequency_hz,
                count,
            } => {
                let k = (t / 0.09).floor();
                let local = t - k * 0.09;
                if k >= f64::from(count) || local > 0.06 {
                    0.0
                } else {
                    let f = if k >= 1.0 && frequency_hz >= 1000.0 {
                        frequency_hz * 4.0 / 3.0
                    } else {
                        frequency_hz
                    };
                    let ramp = (local / 0.003).min(1.0) * ((0.06 - local) / 0.003).min(1.0);
                    (TAU * f * t).sin() * ramp * 0.22
                }
            }
            Sound::Blocked => {
                let on = (t < 0.1) || (0.16..0.26).contains(&t);
                if on {
                    let w = TAU * 330.0 * t;
                    (w.sin() + 0.3 * (3.0 * w).sin()) * 0.18
                } else {
                    0.0
                }
            }
            Sound::Thud { level } => {
                let f = 60.0 + 80.0 * (-t / 0.04).exp();
                let body = (TAU * f * t).sin() * (-t / 0.06).exp();
                let slap = self.tone.lowpass(n, 1200.0, rate) * (-t / 0.02).exp() * 2.0;
                (body + slap) * level * 0.8
            }
            Sound::Splash { .. } => {
                let mut x = 0.0;
                for &g in &self.grains {
                    let u = t - g;
                    if (0.0..0.006).contains(&u) {
                        x += n * (-u / 0.0012).exp();
                    }
                }
                self.filter.bandpass(x, 3000.0, 0.8, rate) * 0.45
            }
            Sound::Opening { duration_s } => {
                let u = (t / duration_s.max(1e-3)).min(1.0);
                let f = 60.0 * 7.0_f64.powf(u);
                let phase = TAU * 60.0 * duration_s * (7.0_f64.powf(u) - 1.0) / 7.0_f64.ln();
                let env = u.sqrt() * ((1.0 - u) / 0.1).min(1.0);
                (phase.sin() * 0.5 + self.filter.bandpass(n, f * 4.0, 0.3, rate)) * env * 0.45
            }
            Sound::Collapse { duration_s } => {
                let u = (t / duration_s.max(1e-3)).min(1.0);
                let f = 420.0 * (40.0_f64 / 420.0).powf(u);
                let crackle = if n > 0.96 { n } else { 0.0 };
                ((TAU * f * t).sin() * 0.5 + crackle) * (1.0 - u) * 0.45
            }
            Sound::Traversal => {
                let u = t / 0.5;
                let f = 300.0 + 2200.0 * (PI * u).sin();
                self.filter.bandpass(n, f, 0.4, rate) * (PI * u.min(1.0)).sin() * 0.6
            }
            Sound::Footstep { level } => {
                let x = self.tone.lowpass(n, 400.0, rate) * (-t / 0.015).exp() * 2.5
                    + (TAU * 90.0 * t).sin() * (-t / 0.02).exp();
                x * level * 0.35
            }
            Sound::Landing { level } => {
                let x = self.tone.lowpass(n, 300.0, rate) * (-t / 0.03).exp() * 2.5
                    + (TAU * 70.0 * t).sin() * (-t / 0.04).exp();
                x * level * 0.6
            }
        };
        self.air.lowpass(s, self.spatial.cutoff_hz, rate)
    }
}

/// Smoothed stereo gains of a continuous source.
#[derive(Debug, Clone, Copy, Default)]
struct Pan {
    left: f64,
    right: f64,
}
impl Pan {
    fn follow(&mut self, target: (f64, f64), k: f64) -> (f64, f64) {
        self.left += k * (target.0 - self.left);
        self.right += k * (target.1 - self.right);
        (self.left, self.right)
    }
}

/// Renders interleaved stereo `f32` samples. Deterministic for a given input sequence.
pub struct Synth {
    rate: f64,
    voices: Vec<Voice>,
    noise: Noise,
    seed: u64,
    ambience: Option<Ambience>,
    volume: f64,
    master: f64,
    time: f64,
    wind: (OnePole, Svf),
    flight: Svf,
    room: f64,
    pans: [Pan; 3],
    levels: [f64; 5],
}
impl Synth {
    pub fn new(rate: u32, volume: f64) -> Self {
        Self {
            rate: f64::from(rate.max(8000)),
            voices: Vec::new(),
            noise: Noise(0x9E37_79B9_7F4A_7C15),
            seed: 1,
            ambience: None,
            volume: volume.clamp(0.0, 1.0),
            master: volume.clamp(0.0, 1.0),
            time: 0.0,
            wind: Default::default(),
            flight: Svf::default(),
            room: 0.0,
            pans: Default::default(),
            levels: [0.0; 5],
        }
    }
    pub fn rate(&self) -> u32 {
        self.rate as u32
    }
    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 1.0);
    }
    pub fn active_voices(&self) -> usize {
        self.voices.len()
    }
    /// Starts the cues and updates the continuous sources.
    pub fn push(&mut self, cues: &[Cue], ambience: Ambience) {
        let c = speed_of_sound(ambience.temperature_c);
        for cue in cues {
            let spatial = cue
                .position_m
                .map_or(Spatial::HEAD, |p| spatial(&ambience.listener, p, c));
            self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut noise = Noise(self.seed | 1);
            let grains = match cue.sound {
                Sound::Splash { grains } => {
                    (0..grains).map(|_| (noise.next() + 1.0) * 0.11).collect()
                }
                _ => Vec::new(),
            };
            if self.voices.len() >= 48 {
                self.voices.remove(0);
            }
            self.voices.push(Voice {
                sound: cue.sound,
                t: -(spatial.delay_s + cue.after_s),
                spatial,
                noise,
                filter: Svf::default(),
                tone: OnePole::default(),
                air: OnePole::default(),
                grains,
            });
        }
        self.ambience = Some(ambience);
    }
    /// Fills `out` (interleaved L, R) and advances time by `out.len() / 2` samples.
    pub fn render(&mut self, out: &mut [f32]) {
        let rate = self.rate;
        let dt = 1.0 / rate;
        let k = 1.0 - (-dt / 0.02).exp();
        let amb = self.ambience;
        let sound_c = speed_of_sound(amb.map_or(20.0, |a| a.temperature_c));
        let place = |p: Vec3| {
            amb.map_or((0.7, 0.7), |a| {
                let s = spatial(&a.listener, p, sound_c);
                (s.left, s.right)
            })
        };
        let hum_pan = amb.and_then(|a| a.hum).map(|(p, _)| place(p));
        let flight_pan = amb.and_then(|a| a.flight).map(|(p, _)| place(p));
        let target_master = self.volume
            * if amb.is_some_and(|a| a.ducked) {
                DUCK_GAIN
            } else {
                1.0
            };
        let km = 1.0 - (-dt / 0.3).exp();
        for frame in out.as_chunks_mut::<2>().0 {
            let (mut l, mut r) = (0.0, 0.0);
            for v in &mut self.voices {
                if v.t >= 0.0 {
                    let x = v.sample(rate);
                    l += x * v.spatial.left;
                    r += x * v.spatial.right;
                }
                v.t += dt;
            }
            if let Some(a) = amb {
                let t = self.time;
                let n = self.noise.next();
                // Room tone: leaky integrated (brown) noise.
                self.room = 0.995 * self.room + 0.02 * n;
                let room = self.room * 0.04 * a.room_tone;
                // Wind: aeroacoustic level ∝ v², with slow gusts.
                let gust =
                    1.0 - a.gust * 0.5 * (1.0 + (TAU * 0.13 * t).sin() * (TAU * 0.31 * t).cos());
                let wind_target = ((a.wind_m_s / 12.0).powi(2)).min(1.0) * gust;
                self.levels[0] += k * 0.1 * (wind_target - self.levels[0]);
                let w = self.wind.0.lowpass(n, 350.0, rate) * 2.0
                    + self.wind.1.bandpass(n, 800.0 + 400.0 * gust, 1.2, rate);
                let wind = w * self.levels[0] * 0.3;
                // Rain: random clicks at a rate ∝ precipitation.
                let rain_rate = (a.rain_mm_h * 30.0).min(600.0);
                let rain = if (n + 1.0) * 0.5 < rain_rate * dt {
                    self.noise.next() * 0.12
                } else {
                    0.0
                };
                let charge_target = a.charge.unwrap_or(0.0);
                self.levels[1] += k * (charge_target - self.levels[1]);
                let fc = 90.0 + 500.0 * self.levels[1] + 6.0 * (TAU * 5.0 * t).sin();
                let charge = (TAU * fc * t).sin()
                    * 0.08
                    * self.levels[1]
                    * f64::from(a.charge.is_some() || self.levels[1] > 1e-3);
                let hum_target = a.hum.map_or(0.0, |h| h.1);
                self.levels[2] += k * (hum_target - self.levels[2]);
                let beat = 1.0 + 0.3 * (TAU * 0.7 * t).sin();
                let hum = ((TAU * 55.0 * t).sin()
                    + 0.5 * (TAU * 110.0 * t).sin()
                    + 0.25 * (TAU * 165.3 * t).sin())
                    * 0.25
                    * beat
                    * self.levels[2];
                let (hl, hr) = self.pans[0].follow(
                    hum_pan.unwrap_or((self.pans[0].left, self.pans[0].right)),
                    k,
                );
                let flight_target = f64::from(a.flight.is_some());
                self.levels[3] += k * (flight_target - self.levels[3]);
                let ff = a.flight.map_or(800.0, |f| f.1.clamp(100.0, 6000.0));
                let whistle = self.flight.bandpass(n, ff, 0.12, rate) * 0.35 * self.levels[3];
                let (fl, fr) = self.pans[1].follow(
                    flight_pan.unwrap_or((self.pans[1].left, self.pans[1].right)),
                    k,
                );
                let bed = room + wind + rain;
                l += bed + charge * 0.7 + hum * hl + whistle * fl;
                r += bed * 0.97 + charge * 0.7 + hum * hr + whistle * fr;
            }
            self.master += km * (target_master - self.master);
            frame[0] = (l * self.master).tanh() as f32;
            frame[1] = (r * self.master).tanh() as f32;
            self.time += dt;
        }
        self.voices.retain(|v| v.t < v.sound.duration_s() + 0.05);
    }
}

/// 16-bit PCM stereo WAV of interleaved samples.
pub fn wav_bytes(samples: &[f32], rate: u32) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes());
    }
    out
}
