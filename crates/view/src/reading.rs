use crate::{KnownFeature, KnownKind};

/// What the character makes of something, as perception sends it (Decision 0130-5 point 9):
/// what sight takes it to be, what touch found it to be, what else it could be, and how each
/// feature is known. The frontend lays it out and decides nothing about which candidate leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The nearest kind broader than every candidate, if they share one.
    pub broader: Option<KnownKind>,
    /// What sight takes it to be, if anything.
    pub guess: Option<KnownKind>,
    /// What touch found it to be, if it was felt: here for a patch, anywhere on it for a look,
    /// as last felt (Decision 0130-10).
    pub felt: Option<KnownKind>,
    /// What else it could be: neither its guess nor what it was felt as.
    pub others: Vec<KnownKind>,
    /// What was made out, each with the senses that made it out (3b.3b settled point 6).
    pub features: Vec<KnownFeature>,
}
