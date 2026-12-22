//! Motion types and calculations for simulated entities.

mod speed;
mod speed_error;

pub use speed::Speed;
pub use speed_error::SpeedError;

use super::{
    spatial::WorldDistance,
    time::{SimDuration, TICKS_PER_SECOND},
};
