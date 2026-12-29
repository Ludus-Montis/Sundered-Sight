use form::{Feature, SenseKind};

/// A feature the character holds of something, and the sense that made it out: how it is
/// known, which the pointer reads back as "by the look of it" or "by the feel of it"
/// (Decisions 0130-1, 0130-3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KnownFeature {
    /// What was made out.
    pub feature: Feature,
    /// The sense that made it out.
    pub by: SenseKind,
}
