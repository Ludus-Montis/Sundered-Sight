//! Motion types and calculations for simulated entities.

mod speed;
mod speed_error;

use super::spatial::WorldDistance;
use super::time::{SimDuration, TICKS_PER_SECOND};

pub use speed::Speed;
pub use speed_error::SpeedError;
