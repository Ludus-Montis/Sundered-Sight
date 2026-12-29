use crate::spatial::WorldDistance;

/// The volume movement uses to decide whether a body fits and can stand: an upright cylinder,
/// its height, its radius and how high it steps, in its current stance. Hit volumes and
/// silhouettes are separate views of the same body (#53, #57).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct BodyExtent {
    /// From its feet to the top of its head.
    pub(super) height: WorldDistance,
    /// The most it can climb or drop in one step.
    pub(super) step_height: WorldDistance,
    /// From its centre to its side.
    pub(super) radius: WorldDistance,
}
