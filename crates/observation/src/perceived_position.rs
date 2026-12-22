use quantities::spatial::{WorldDistance, WorldPosition};

/// Where a subject seemed to be to the sense that reported it, which need not be where
/// it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PerceivedPosition {
    /// Somewhere within `precision` of `at`.
    At {
        /// Where the subject seemed to be.
        at: WorldPosition,
        /// How far from `at` the subject may truly be; zero when the sense is exact.
        precision: WorldDistance,
    },
    // Toward,
    // Unplaced
}
