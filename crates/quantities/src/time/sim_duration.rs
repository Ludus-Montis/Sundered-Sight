use super::TICKS_PER_SECOND;

/// A length of simulation time, measured in whole ticks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SimDuration {
    ticks: u64,
}

impl SimDuration {
    const MILLIS_PER_SECOND: u64 = 1000;

    /// Creates a duration from a tick count.
    pub const fn from_ticks(ticks: u64) -> Self {
        Self { ticks }
    }

    /// Returns this duration's length in ticks.
    pub fn ticks(self) -> u64 {
        self.ticks
    }

    /// Returns this duration's length in seconds.
    #[expect(
        clippy::cast_precision_loss,
        reason = "precision is lost only for durations far longer than play"
    )]
    pub fn seconds(self) -> f64 {
        self.ticks as f64 / TICKS_PER_SECOND as f64
    }

    /// Converts a millisecond count to simulation ticks, rounding to the nearest tick.
    pub fn from_millis(millis: u64) -> Self {
        let full_seconds = millis / Self::MILLIS_PER_SECOND;
        let remaining_millis = millis % Self::MILLIS_PER_SECOND;

        // Split the conversion into whole seconds and a remainder, then perform
        // integer division on the remainder. Adding half a divisor (+1/2) before
        // division rounds the remainder to the nearest tick rather than down.
        Self {
            ticks: (full_seconds * TICKS_PER_SECOND)
                + ((remaining_millis * TICKS_PER_SECOND + (Self::MILLIS_PER_SECOND / 2))
                    / Self::MILLIS_PER_SECOND),
        }
    }
}

#[cfg(test)]
#[path = "sim_duration.tests.rs"]
mod tests;
