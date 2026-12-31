use form::Feature;

use crate::{Guess, KnownFeature, KnownKind};

/// What the character makes of something, as perception sends it (Decision 0130-5 point 9):
/// what it is taken to be and how, what else it could be, and how each feature is known. The
/// frontend lays it out and decides nothing about which candidate leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    /// The nearest kind broader than every candidate, if they share one.
    pub broader: Option<KnownKind>,
    /// What it is taken to be, if anything.
    pub guess: Option<Guess>,
    /// What else it could be.
    pub others: Vec<KnownKind>,
    /// What was made out, each with the senses that made it out (3b.3b settled point 6).
    pub features: Vec<KnownFeature>,
    /// What it is taken to be like, one banded feature per property: a look as it looks, or
    /// as it was last felt once felt (Decision 0130-9); a patch as it was felt (spec 0130,
    /// 3b.3c settled point 1). What the frontend draws it by.
    pub substance: Vec<Feature>,
}
