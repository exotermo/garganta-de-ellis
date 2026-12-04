//! Bounded work per UI frame with explicit backlog. No lost or enlarged physics ticks.
use crate::{Error, Result};
#[derive(Debug)]
pub struct FixedClock {
    step: f64,
    pending: f64,
    max_steps: u32,
}
#[derive(Debug, Copy, Clone)]
pub struct ClockBatch {
    pub ticks: u32,
    pub backlog_s: f64,
    pub alpha: f64,
}
impl FixedClock {
    pub fn new(step: f64, max_steps: u32) -> Result<Self> {
        if !step.is_finite() || step <= 0.0 || max_steps == 0 {
            return Err(Error("invalid fixed clock".into()));
        }
        Ok(Self {
            step,
            pending: 0.0,
            max_steps,
        })
    }
    pub fn accumulate(&mut self, elapsed_s: f64) -> Result<ClockBatch> {
        if !elapsed_s.is_finite() || elapsed_s < 0.0 || !(self.pending + elapsed_s).is_finite() {
            return Err(Error("invalid elapsed time".into()));
        }
        self.pending += elapsed_s;
        let ticks = (self.pending / self.step + 1e-10)
            .floor()
            .min(self.max_steps as f64) as u32;
        self.pending = (self.pending - f64::from(ticks) * self.step).max(0.0);
        Ok(ClockBatch {
            ticks,
            backlog_s: self.pending,
            alpha: (self.pending / self.step).clamp(0.0, 1.0),
        })
    }
    pub fn reset(&mut self) {
        self.pending = 0.0;
    }
}
