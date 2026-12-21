use super::{Intent, Physique, WorldPosition};

/// One character as the world keeps it.
pub(super) struct Character {
    pub(super) position: WorldPosition,
    pub(super) physique: Physique,
    pub(super) intent: Intent,
}
