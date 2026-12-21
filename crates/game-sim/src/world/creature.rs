use super::{Intent, Physique, WorldPosition};

/// One creature as the world keeps it.
pub(super) struct Creature {
    pub(super) position: WorldPosition,
    pub(super) physique: Physique,
    pub(super) intent: Intent,
}
