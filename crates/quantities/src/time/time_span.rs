use super::{SimDuration, TimeSpanError};
use crate::numeric::positive_zero;

/// A span of time in seconds, any fraction of a tick (Decision 0184-16): how long a movement
/// takes. Simulation truth counts whole ticks in `SimDuration`; a span is made from one where a
/// rule needs fractions, and never turns back. Always finite and never negative.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TimeSpan {
    seconds: f64,
}

impl TimeSpan {
    /// No time.
    pub const ZERO: TimeSpan = TimeSpan { seconds: 0.0 };

    /// A span of `seconds`.
    ///
    /// # Errors
    /// - [`TimeSpanError::NotFinite`] if `seconds` is NaN or infinite.
    /// - [`TimeSpanError::Negative`] if `seconds` is below zero.
    pub fn from_seconds(seconds: f64) -> Result<TimeSpan, TimeSpanError> {
        if !seconds.is_finite() {
            Err(TimeSpanError::NotFinite)
        } else if seconds < 0.0 {
            Err(TimeSpanError::Negative)
        } else {
            Ok(Self {
                seconds: positive_zero(seconds),
            })
        }
    }

    /// The span `duration`'s whole ticks last.
    pub fn of(duration: SimDuration) -> TimeSpan {
        Self {
            seconds: duration.seconds(),
        }
    }

    /// The span in seconds.
    pub fn seconds(self) -> f64 {
        self.seconds
    }

    /// The shorter of this span and `other`.
    #[must_use]
    pub fn min(self, other: TimeSpan) -> TimeSpan {
        if other < self { other } else { self }
    }

    /// The longer of this span and `other`.
    #[must_use]
    pub fn max(self, other: TimeSpan) -> TimeSpan {
        if other > self { other } else { self }
    }

    /// This span `by` times over, held finite and never below no time.
    #[must_use]
    pub fn scaled_by(self, by: f64) -> TimeSpan {
        let seconds = self.seconds * by;
        if seconds.is_nan() || seconds <= 0.0 {
            Self::ZERO
        } else {
            Self {
                seconds: seconds.min(f64::MAX),
            }
        }
    }

    /// How many of `whole` this span is: a share, unbounded if `whole` is no time.
    pub fn share_of(self, whole: TimeSpan) -> f64 {
        self.seconds / whole.seconds
    }
}
