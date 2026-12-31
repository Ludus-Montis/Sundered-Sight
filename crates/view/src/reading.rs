use crate::{Guess, KnownFeature, KnownKind};

/// What the character makes of something, as perception sends it (Decision 0130-5 point 9):
/// what the sense that first made it out takes it to be, what a later sense found it to be,
/// what else it could be, and how each feature is known. The frontend lays it out and decides
/// nothing about which candidate leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The nearest kind broader than every candidate, if they share one.
    pub broader: Option<KnownKind>,
    /// What the sense that first made it out takes it to be, if anything (Decision 0130-11).
    pub guess: Option<Guess>,
    /// What a later sense found it to be, if it was made out again: for a look, as last felt
    /// anywhere on it; for a patch, here (Decisions 0130-10, 0130-11).
    pub found: Option<Guess>,
    /// What else it could be: neither its guess nor what was found.
    pub others: Vec<KnownKind>,
    /// What was made out, each with the senses that made it out (3b.3b settled point 6).
    pub features: Vec<KnownFeature>,
}
