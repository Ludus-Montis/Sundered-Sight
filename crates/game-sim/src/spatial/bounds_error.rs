/// Why [`WorldBounds`](super::WorldBounds) could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BoundsError {
    /// `min` is greater than `max` on at least one axis.
    Inverted,
}
