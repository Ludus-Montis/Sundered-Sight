use quantities::spatial::{WorldDistance, WorldPosition};

/// Where the character believes a thing is, in whatever form it can (spec 0006, 3a.3).
///
/// One form so far. Like `observation::PerceivedPosition`, it gains a bearing (`Toward`), an
/// area perception has inferred (`Within`) and no place at all (`Unplaced`) with the senses
/// that need them (#92).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BeliefLocation {
    /// Somewhere within `precision` of `at`.
    At {
        /// Where the character believes the thing is.
        at: WorldPosition,
        /// How far from `at` the thing may truly be; zero while sight is exact.
        precision: WorldDistance,
    },
}
