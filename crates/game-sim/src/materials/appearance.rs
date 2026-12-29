use super::SrgbColour;

/// How a material looks: the visual properties sight can make out (Decision 0094-1).
/// Materials that look alike share one appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Appearance {
    /// Its colour.
    pub colour: SrgbColour,
}
