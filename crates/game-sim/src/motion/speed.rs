use super::{SimDuration, TICKS_PER_SECOND, WorldDistance, speed_error::SpeedError};

/// How fast something moves: metres per second, finite and never negative.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Speed {
    metres_per_second: f64,
}

impl Speed {
    /// Creates a speed from a finite, non-negative value in metres per second./// Creates a speed from a value in metres per second.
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
                metres_per_second: if value == -0.0 { 0.0 } else { value },
            })
        }
    }

    /// Returns the distance travelled at this speed over `duration`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Precision lost at a play duration well exceeding expectations"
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
