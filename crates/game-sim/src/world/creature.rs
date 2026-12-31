use super::{Contacts, Intent, Motion, Physique};

/// One creature as the world keeps it.
pub(super) struct Creature {
    pub(super) motion: Motion,
    pub(super) physique: Physique,
    pub(super) intent: Intent,
    /// What its body met on the last step, or when it was spawned.
    pub(super) contacts: Contacts,
}
