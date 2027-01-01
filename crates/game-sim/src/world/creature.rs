use super::{Contacts, Intent, Motion, Physique, Trial, jumping::Jump, mantle::Mantle};

/// One creature as the world keeps it.
pub(super) struct Creature {
    pub(super) motion: Motion,
    pub(super) physique: Physique,
    pub(super) intent: Intent,
    /// What its body met on the last step, or when it was spawned.
    pub(super) contacts: Contacts,
    /// What its jump is doing.
    pub(super) jump: Jump,
    /// How its jump and walking are being tried (THROWAWAY, spec 0184, 4.1 point 3).
    pub(super) trial: Trial,
    /// The climb onto a ledge it caught, while it lasts (THROWAWAY until 4.4, point 11).
    pub(super) mantle: Option<Mantle>,
}
