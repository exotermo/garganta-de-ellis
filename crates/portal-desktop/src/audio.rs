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
