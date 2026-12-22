use super::{Intent, Physique};
use crate::spatial::WorldPosition;

/// One creature as the world keeps it.
pub(super) struct Creature {
    pub(super) position: WorldPosition,
    pub(super) physique: Physique,
    pub(super) intent: Intent,
}
