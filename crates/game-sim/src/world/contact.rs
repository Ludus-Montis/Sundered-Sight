use crate::{materials::MaterialId, spatial::WorldPosition};

/// Where a creature's body meets solid terrain, and what the terrain is made of there: truth,
/// for the senses to read (Decision 0130-3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    /// A point of the solid the body meets.
    pub at: WorldPosition,
    /// What it is made of.
    pub material: MaterialId,
}

// THROWAWAY until #141: contacts per body part, a list of (part, contact), as anatomy or a
// physics engine reports them; the capsule body has only its feet and its side.
/// What a creature's body met on the last step, or when it was spawned.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Contacts {
    /// The ground just below its feet, if it stands on any.
    pub underfoot: Option<Contact>,
    /// The solid that refused its last move, if one did.
    pub pressed: Option<Contact>,
}
