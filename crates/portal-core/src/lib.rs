//! Deterministic portal-device model. No window, GPU, files, or wall clock in simulation.
//! Equations and limits: `docs/matematica/README.md` and `docs/modelos-fisicos.md`.
pub mod calibration;
pub mod clock;
pub mod config;
pub mod domain;
pub mod drape;
pub mod environment;
pub mod firing;
pub mod geodesy;
pub mod handheld;
pub mod liquid_settings;
pub mod math;
pub mod network;
pub mod opening;
pub mod physics;
pub mod player;
pub mod propulsion;
pub mod rift_settings;
pub mod scene;
pub mod simulation;
pub mod spacetime;
pub mod units;

pub use config::Config;
pub use domain::{Command, DomainEvent, EventKind, Snapshot, State};
pub use simulation::Simulation;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub String);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
