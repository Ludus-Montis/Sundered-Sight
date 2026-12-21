use super::WorldDistance;

/// The space a body takes up and how high it can step, as it stands right now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct BodyExtent {
    /// From its feet to the top of its head.
    pub(super) height: WorldDistance,
    /// The most it can climb or drop in one step.
    pub(super) step_height: WorldDistance,
}
