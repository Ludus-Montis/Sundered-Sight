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

    /// Returns the rate in turns per second.
    pub fn turns_per_second(self) -> f64 {
        self.turns_per_second
    }
}
