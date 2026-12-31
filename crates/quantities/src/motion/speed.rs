use super::{SimDuration, TICKS_PER_SECOND, WorldDistance, speed_error::SpeedError};
use crate::numeric::positive_zero;

/// How fast something moves: metres per second, finite and never negative.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Speed {
    metres_per_second: f64,
}

impl Speed {
    /// Creates a speed from a finite, non-negative value in metres per second.
    ///
    /// # Errors
    /// - [`SpeedError::NotFinite`] if the value is NaN or infinite.
    /// - [`SpeedError::Negative`] if the value is below zero.
    pub fn from_metres_per_second(value: f64) -> Result<Speed, SpeedError> {
        if !value.is_finite() {
            Err(SpeedError::NotFinite)
        } else if value < 0.0 {
            Err(SpeedError::Negative)
        } else {
            Ok(Self {
                metres_per_second: positive_zero(value),
            })
        }
    }

    /// A speed from a value the caller shows is finite and not negative, such as a length.
    pub(crate) fn from_finite(value: f64) -> Speed {
        Self {
            metres_per_second: positive_zero(value.max(0.0)),
        }
    }

    /// Returns the speed in metres per second.
    pub fn metres_per_second(self) -> f64 {
        self.metres_per_second
    }

    /// Returns the distance travelled at this speed over `duration`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "precision is lost only for play far longer than expected"
    )]
    pub fn distance_in(self, duration: SimDuration) -> WorldDistance {
        WorldDistance::from_metres(
            self.metres_per_second * (duration.ticks() as f64 / TICKS_PER_SECOND as f64),
        )
        .unwrap_or(WorldDistance::MAX)
    }
}

#[cfg(test)]
#[path = "speed.tests.rs"]
mod tests;
