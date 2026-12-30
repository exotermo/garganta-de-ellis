use crate::{math::Vec3, physics::ballistics::Body};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum State {
    Idle,
    Charging,
    Firing,
    InFlight,
    Opening,
    Stable,
    Collapsing,
}
impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Idle => "IDLE",
            Self::Charging => "CHARGING",
            Self::Firing => "FIRING",
            Self::InFlight => "IN_FLIGHT",
            Self::Opening => "OPENING",
            Self::Stable => "STABLE",
            Self::Collapsing => "COLLAPSING",
        }
    }
}
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Fire,
    Cancel,
    SelectDestination {
        index: usize,
    },
    /// Move the handheld device: muzzle position and sight line, SI world frame.
    Aim {
        emitter_m: Vec3,
        sight: Vec3,
    },
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Busy,
    InsufficientFluid,
    InvalidDestination,
    Cancelled,
    GroundImpact,
    OutsideWall,
    SurfaceTooSmall,
    FlightExpired,
    NumericalInstability,
    EnergyDepleted,
    DurationElapsed,
    TemperatureOutsideEnvelope,
    WindOutsideEnvelope,
    PrecipitationOutsideEnvelope,
    VisibilityInsufficient,
    NoSolidTarget,
    TargetOccluded,
    TargetTooClose,
    TargetTooFar,
    PredictedMiss,
    ObstacleImpact,
    DestinationUnconfirmed,
    ExitSurfaceTooSmall,
    FieldPhaseMismatch,
    EnergyBudgetExceeded,
    FieldEnergyInsufficient,
    InvalidAim,
    PropellantDepleted,
    /// More than `portal.max_open` portals: the oldest one collapses.
    PortalLimit,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum EventKind {
    StateChanged {
        from: State,
        to: State,
    },
    CommandRejected {
        reason: Reason,
    },
    DestinationSelected {
        index: usize,
    },
    ShotFired {
        mass_kg: f64,
        volume_ml: f64,
    },
    FluidLow {
        remaining_ml: f64,
    },
    Impact {
        position: Vec3,
        flight_s: f64,
        /// Face the mark landed on.
        surface: crate::scene::Surface,
        /// Center of the opening; differs from `position` when it slid to fit the face.
        opening_center: Option<Vec3>,
        /// Outward normal and long axis of the opening, when it fits.
        opening_normal: Option<Vec3>,
        opening_up: Option<Vec3>,
    },
    ShotMissed {
        reason: Reason,
    },
    ObstacleImpact {
        obstacle: String,
        position: Vec3,
        flight_s: f64,
    },
    /// `id` is the shot number (`shots_fired`) that opened the portal.
    PortalOpened {
        id: u64,
        destination: usize,
    },
    PortalClosing {
        id: u64,
        reason: Reason,
    },
    PortalClosed {
        id: u64,
        reason: Reason,
    },
    PortalPairLinked {
        id: u64,
        destination: usize,
        entry: crate::network::Mouth,
        exit: crate::network::Mouth,
    },
    FieldEnergized {
        deposited_j: f64,
        conversion_loss_j: f64,
        positive_phase_j: f64,
        opposite_phase_j: f64,
    },
    FieldReleased {
        heat_j: f64,
    },
    /// Real launch energy of a CO2 or spring shot; absent for fixed-speed propulsion.
    PropellantUsed {
        muzzle_speed_m_s: f64,
        kinetic_j: f64,
        input_work_j: f64,
        gas_used_kg: f64,
        gas_remaining_kg: f64,
        recoil_impulse_n_s: f64,
    },
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEvent {
    pub tick: u64,
    pub sequence: u64,
    pub time_s: f64,
    pub kind: EventKind,
}
#[derive(Debug, Copy, Clone, Serialize)]
pub struct Impact {
    pub position: Vec3,
    pub flight_s: f64,
    /// Center of the opening anchored at the mark (`portal.slide_to_fit`).
    pub opening_center_m: Vec3,
    /// Face the mark landed on, and the outward normal and long axis of the opening.
    pub surface: crate::scene::Surface,
    pub opening_normal: Vec3,
    pub opening_up: Vec3,
    /// Mark molded to the terrain (`portal.drape`); None for a flat opening.
    pub drape: Option<crate::drape::Drape>,
}
impl Impact {
    /// The entry mouth anchored at this impact.
    pub fn mouth(&self) -> crate::network::Mouth {
        crate::network::Mouth::new(self.opening_center_m, self.opening_normal, self.opening_up)
    }
}
/// One open portal (opening, stable or collapsing). The newest shot's portal follows the
/// main `state`; earlier ones keep their own cycle after a new shot.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PortalView {
    pub id: u64,
    pub destination: usize,
    pub stage: State,
    pub stage_entered_s: f64,
    /// When the mark landed and the portal began to open.
    pub opened_s: f64,
    pub aperture: f64,
    pub impact: Impact,
    /// Entry and exit mouths, when `network.enabled`.
    pub pair: Option<crate::network::PortalPair>,
}
impl PortalView {
    /// Stable and fully open: the body may cross.
    pub fn passable(&self) -> bool {
        self.stage == State::Stable && self.aperture >= 1.0 - 1e-6
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub field_ledger: crate::network::FieldLedger,
    /// Pair of the newest shot's portal while the main `state` holds it open.
    pub portal_pair: Option<crate::network::PortalPair>,
    /// Every open portal, oldest first; the newest shot's one (if open) is last.
    pub portals: Vec<PortalView>,
    pub energy_plan: Option<crate::network::EnergyPlan>,
    pub environment: crate::environment::EnvironmentSnapshot,
    pub first_solid: Option<crate::scene::RangeHit>,
    pub last_fire_assessment: Option<crate::firing::Assessment>,
    pub tick: u64,
    pub time_s: f64,
    pub state: State,
    pub state_entered_s: f64,
    pub energy_j: f64,
    pub capacity_j: f64,
    pub fluid_ml: f64,
    pub charge_fraction: f64,
    pub stability_percent: f64,
    pub remaining_s: f64,
    pub aperture: f64,
    pub destination: usize,
    pub destination_name: String,
    pub projectile: Option<Body>,
    pub flight_s: f64,
    pub last_impact: Option<Impact>,
    pub shots_fired: u64,
    /// Current device pose; equals the configured emitter/aim unless aimed.
    pub device: crate::handheld::DevicePose,
    /// Barrel direction and speed the next shot uses (after any fire-control correction).
    pub launch_direction: Vec3,
    pub muzzle_speed_m_s: f64,
    pub propellant_kg: f64,
    pub shot_plan: Option<crate::propulsion::ShotPlan>,
    pub fire_solution: Option<crate::handheld::FireSolution>,
    /// Multi-zone surface scan; only computed when `handheld.enabled`.
    pub scan: Option<crate::handheld::SurfaceScan>,
}
