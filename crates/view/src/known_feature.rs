use form::{Feature, SenseKind};

/// A feature the character holds of something, and the senses that made it out: how it is
/// known, which the pointer reads back as "looks", "feels" or both (Decisions 0130-1, 0130-3;
/// spec 0130, 3b.3b settled point 6). Two or more senses confirm it; senses that disagree
/// each give a feature of their own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownFeature {
    /// What was made out.
    pub feature: Feature,
    /// The senses that made it out, in `SenseKind` order.
    pub by: Vec<SenseKind>,
}
