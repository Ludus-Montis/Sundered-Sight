//! Simulation time: whole ticks, 30 to a second (Decision 0016-1).

mod sim_duration;
mod sim_time;

pub use sim_duration::SimDuration;
pub use sim_time::SimTime;

/// How many ticks make one second of simulation time (Decision 0016-1).
pub const TICKS_PER_SECOND: u64 = 30;
