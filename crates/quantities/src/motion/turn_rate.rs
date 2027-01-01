use std::num::NonZeroU32;

use super::TurnRateError;

/// How fast something turns: whole turns per second, finite and above zero.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct TurnRate {
    turns_per_second: f64,
}

impl TurnRate {
    /// Creates a turn rate from a finite value in turns per second, above zero.
    ///
    /// # Errors
    /// - [`TurnRateError::NotFinite`] if the value is NaN or infinite.
    /// - [`TurnRateError::NotPositive`] if the value is zero or below.
    pub fn from_turns_per_second(value: f64) -> Result<TurnRate, TurnRateError> {
        if !value.is_finite() {
            Err(TurnRateError::NotFinite)
        } else if value <= 0.0 {
            Err(TurnRateError::NotPositive)
        } else {
            Ok(Self {
                turns_per_second: value,
            })
        }
    }

    /// A rate of whole `degrees` a second: finite and above zero by its type, so it needs no
    /// check and can make a constant.
    pub const fn from_degrees_per_second(degrees: NonZeroU32) -> TurnRate {
        // u32 to f64 is exact; `f64::from` isn't usable in a const fn.
        let whole = degrees.get() as f64;
        TurnRate {
            turns_per_second: whole / 360.0,
        }
    }

    /// Returns the rate in turns per second.
    pub fn turns_per_second(self) -> f64 {
        self.turns_per_second
    }
}

#[cfg(test)]
#[path = "turn_rate.tests.rs"]
mod tests;
