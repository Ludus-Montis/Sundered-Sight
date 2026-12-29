use super::{Hardness, SrgbColour, Texture};

/// How a material looks: the visual properties sight can make out (Decision 0094-1).
/// Materials that look alike share one appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    /// Its colour.
    pub colour: SrgbColour,
    /// How hard it looks: apparent, so it can differ from a material's own (Decision
    /// 0130-4). Chalk looks as hard as the rock it looks like.
    pub hardness: Hardness,
    /// How it looks as if it would feel: apparent, as `hardness` is.
    pub texture: Texture,
}
