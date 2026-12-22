use std::ops::Add;

use super::sim_duration::SimDuration;

/// A point in simulation time.
///
/// Stores the number of ticks elapsed since the world began. `SimTime`
/// values can be compared and advanced by a [`SimDuration`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct SimTime {
    ticks: u64,
}

impl SimTime {
    /// The beginning of the simulation timeline, at zero elapsed ticks.
    pub const START: Self = Self { ticks: 0 };
}

impl Add<SimDuration> for SimTime {
    type Output = Self;

    fn add(self, rhs: SimDuration) -> Self::Output {
        Self {
            ticks: self.ticks.saturating_add(rhs.ticks()),
        }
    }
}

#[cfg(test)]
#[path = "sim_time.tests.rs"]
mod tests;
