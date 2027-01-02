//! Simulation time: whole ticks, 30 to a second (Decision 0016-1), and spans of seconds for
//! how long a movement takes (Decision 0184-16).

mod sim_duration;
mod sim_time;
mod time_span;
mod time_span_error;

pub use sim_duration::SimDuration;
pub use sim_time::SimTime;
pub use time_span::TimeSpan;
pub use time_span_error::TimeSpanError;

/// How many ticks make one second of simulation time (Decision 0016-1).
pub const TICKS_PER_SECOND: u64 = 30;
