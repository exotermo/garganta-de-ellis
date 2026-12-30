//! Sound output. `Track` drives the pure synthesizer of `portal_render::audio` from the
//! simulation ticks and keeps the samples for `--audio-out`; the window also plays them.
use portal_core::{Config, Snapshot, domain::DomainEvent, math::Vec3, player::ViewPose};
use portal_render::audio::{BodyMotion, Director, Listener, SAMPLE_RATE, Synth};

pub struct Track {
    director: Director,
    synth: Synth,
    /// Fractional samples carried between ticks, so the track keeps exact time.
    carry: f64,
    pub samples: Vec<f32>,
    keep: bool,
}
impl Track {
    /// `keep` stores every sample (for a WAV); otherwise `tick` returns them only.
    pub fn new(rate: u32, volume: f64, keep: bool) -> Self {
        Self {
            director: Director::new(),
            synth: Synth::new(rate, volume),
            carry: 0.0,
            samples: Vec::new(),
            keep,
        }
    }
    pub fn listener(pose: ViewPose) -> Listener {
        Listener {
            position_m: pose.position_m,
            forward: pose.forward,
            up: pose.up,
        }
    }
    /// The fixed configured camera of the scene views.
    pub fn scene_listener(c: &Config) -> Listener {
        let l = &c.render.liquid;
        Listener {
            position_m: l.camera_position_m,
            forward: (l.camera_target_m - l.camera_position_m)
                .normalized()
                .unwrap_or(Vec3::Z),
            up: Vec3::Y,
        }
    }
    /// One physics tick of sound: cues from the snapshot and events, then `dt` of samples.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        c: &Config,
        s: &Snapshot,
        events: &[DomainEvent],
        listener: Listener,
        body: Option<BodyMotion>,
        splashed: u64,
        ducked: bool,
        dt: f64,
    ) -> Vec<f32> {
        let (cues, ambience) = self
            .director
            .observe(c, s, events, listener, body, splashed, ducked, dt);
        self.synth.push(&cues, ambience);
        let exact = dt * f64::from(self.synth.rate()) + self.carry;
        let frames = exact.floor();
        self.carry = exact - frames;
        let mut out = vec![0.0; frames as usize * 2];
        self.synth.render(&mut out);
        if self.keep {
            self.samples.extend_from_slice(&out);
        }
        out
    }
    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(
            path,
            portal_render::audio::wav_bytes(&self.samples, self.synth.rate()),
        )
    }
}
/// Default device-independent rate for files.
pub const FILE_RATE: u32 = SAMPLE_RATE;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};

/// Live output: the window thread renders ticks into a queue, the device callback drains
/// it. The queue starts playing at `PRIME_S` of audio and never holds more than `MAX_S`.
pub struct Speaker {
    track: Track,
    queue: Arc<Mutex<VecDeque<f32>>>,
    _stream: cpal::Stream,
    pub description: String,
    rate: u32,
}
pub const PRIME_S: f64 = 0.05;
pub const MAX_S: f64 = 0.25;
impl Speaker {
    /// Default output device of the default host. Errors (no device, RDP without audio,
    /// unsupported format) are returned for the caller to warn and continue silently.
    pub fn open(volume: f64) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or("no default audio output device")?;
        let supported = device
            .default_output_config()
            .map_err(|e| format!("audio output config: {e}"))?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let rate = config.sample_rate;
        let queue = Arc::new(Mutex::new(VecDeque::new()));
        let stream = match format {
            cpal::SampleFormat::F32 => build::<f32>(&device, config, queue.clone()),
            cpal::SampleFormat::I16 => build::<i16>(&device, config, queue.clone()),
            cpal::SampleFormat::I32 => build::<i32>(&device, config, queue.clone()),
            cpal::SampleFormat::U16 => build::<u16>(&device, config, queue.clone()),
            other => return Err(format!("unsupported audio sample format {other}")),
        }?;
        stream.play().map_err(|e| format!("audio play: {e}"))?;
        Ok(Self {
            track: Track::new(rate, volume, false),
            queue,
            _stream: stream,
            description: format!("{} Hz, {} canais, {format}", rate, config.channels),
            rate,
        })
    }
    /// One physics tick (or, while paused, the elapsed real time with `ducked`).
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        c: &Config,
        s: &Snapshot,
        events: &[DomainEvent],
        listener: Listener,
        body: Option<BodyMotion>,
        splashed: u64,
        ducked: bool,
        dt: f64,
    ) {
        let out = self
            .track
            .tick(c, s, events, listener, body, splashed, ducked, dt);
        if let Ok(mut q) = self.queue.lock() {
            q.extend(out);
            let max = (MAX_S * f64::from(self.rate)) as usize * 2;
            let excess = q.len().saturating_sub(max);
            q.drain(..excess);
        }
    }
}
fn build<T>(
    device: &cpal::Device,
    config: cpal::StreamConfig,
    queue: Arc<Mutex<VecDeque<f32>>>,
) -> Result<cpal::Stream, String>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let channels = usize::from(config.channels).max(1);
    let prime = (PRIME_S * f64::from(config.sample_rate)) as usize * 2;
    let mut primed = false;
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
                let mut q = match queue.lock() {
                    Ok(q) => q,
                    Err(_) => return,
                };
                if !primed && q.len() >= prime {
                    primed = true;
                }
                for frame in data.chunks_mut(channels) {
                    let (l, r) = if primed && q.len() >= 2 {
                        (q.pop_front().unwrap_or(0.0), q.pop_front().unwrap_or(0.0))
                    } else {
                        // Underrun: silence, and wait for the queue to refill.
                        primed = false;
                        (0.0, 0.0)
                    };
                    for (i, sample) in frame.iter_mut().enumerate() {
                        let x = match (channels, i) {
                            (1, _) => 0.5 * (l + r),
                            (_, 0) => l,
                            (_, 1) => r,
                            _ => 0.5 * (l + r),
                        };
                        *sample = T::from_sample(x);
                    }
                }
            },
            |e| eprintln!("portal-desktop: audio: {e}"),
            None,
        )
        .map_err(|e| format!("audio stream: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "opens the default audio device; run explicitly with --ignored"]
    fn the_default_device_drains_the_queue_at_volume_zero() {
        let c = Config::default();
        let s = portal_core::Simulation::new(c.clone()).unwrap().snapshot();
        let mut speaker = Speaker::open(0.0).expect("audio device");
        let listener = Track::scene_listener(&c);
        for _ in 0..30 {
            speaker.tick(&c, &s, &[], listener, None, 0, false, 0.01);
        }
        let queued = speaker.queue.lock().unwrap().len();
        std::thread::sleep(std::time::Duration::from_millis(600));
        let left = speaker.queue.lock().unwrap().len();
        println!("{} queued={queued} left={left}", speaker.description);
        assert!(queued > 0 && left < queued, "callback did not consume");
    }
}
