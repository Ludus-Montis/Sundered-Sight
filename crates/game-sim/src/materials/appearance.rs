use super::{SrgbColour, Substance};

/// How a material looks: the visual properties sight can make out (Decision 0094-1).
/// Materials that look alike share one appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    /// Its colour.
    pub colour: SrgbColour,
    /// Its apparent substance, which can differ from a material's own (Decision 0130-4):
    /// chalk appears as hard and as rough as the rock it looks like.
    pub substance: Substance,
}
