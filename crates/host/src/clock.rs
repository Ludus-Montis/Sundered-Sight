use std::time::Duration;

use quantities::{progress::Progress, time::TICKS_PER_SECOND};

use crate::MAX_ADVANCE;

const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// Turns real time into whole ticks, carrying what is left over (Decision 0095-3).
#[derive(Default)]
pub(crate) struct Clock {
    /// Real time not yet a whole tick, in nanoseconds × `TICKS_PER_SECOND`: always below
    /// `NANOS_PER_SECOND`, which is exactly one tick.
    carried: u128,
}

impl Clock {
    /// Adds `elapsed`, at most `MAX_ADVANCE`, and returns how many whole ticks it completes.
    pub(crate) fn advance(&mut self, elapsed: Duration) -> u64 {
        let elapsed = elapsed.min(MAX_ADVANCE);
        self.carried += elapsed.as_nanos() * u128::from(TICKS_PER_SECOND);
        let ticks = self.carried / NANOS_PER_SECOND;
        self.carried %= NANOS_PER_SECOND;
        u64::try_from(ticks).unwrap_or(u64::MAX) // at most 8; the fallback never happens
    }

    /// How far real time has run toward the next tick.
    pub(crate) fn progress(&self) -> Progress {
        // Below 1e9, so it fits a u32, and a u32 converts to f64 exactly.
        let carried = u32::try_from(self.carried).unwrap_or(0);
        Progress::new(f64::from(carried) / 1e9).unwrap_or(Progress::NONE)
    }
}
