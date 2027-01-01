//! The poser's input (Decision 0184-15 point 2): what the simulation says the capsule does this
//! tick, and the ground under a planned foot.

use quantities::{
    motion::{Acceleration, Velocity},
    spatial::{Direction, WorldCoordinate, WorldPosition},
};

/// What the capsule does this tick, filled by the simulation: plain data.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moving {
    /// Where the capsule's feet are.
    pub at: WorldPosition,
    /// How fast it moves.
    pub velocity: Velocity,
    /// How its legs speed it up: never a push, which is 4.3's balance to answer.
    pub acceleration: Acceleration,
    /// The way it faces: horizontal.
    pub facing: Direction,
    /// Where it is told to look, if anywhere.
    pub look: Option<Direction>,
    /// Whether it stands on the ground.
    pub on_ground: bool,
    /// Whether it runs.
    pub running: bool,
    /// How far a held jump is charged, 0 to 1.
    pub charge: Option<f64>,
    /// How far into its tuck a rising jump is, 0 to 1.
    pub rising: Option<f64>,
}

/// The ground the feet stand on: the simulation answers from its terrain.
pub trait Ground {
    /// The top of the ground under `at`'s east and north that a foot stepping from `at`'s
    /// height would stand on, if there is ground to stand on.
    fn ground_under(&self, at: WorldPosition) -> Option<WorldCoordinate>;
}
