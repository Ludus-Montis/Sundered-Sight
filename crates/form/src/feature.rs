use crate::{Bands, PerceivedColour, Property};

/// A cue a sense reports of what it perceives, never an interpretation of it (Decisions
/// 0021-1, 0094-1). Each sense reports only the kinds it can reach: one that makes out
/// appearances, colour and an apparent substance; one that reaches a material, its own
/// substance (Decisions 0130-3, 0130-4).
/// Kept in `form` beside the palette that lists features (Decision 0110-1); `observation`
/// re-exports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    /// A colour, as the sense made it out.
    Colour(PerceivedColour),
    /// Where on a property's scale the sense placed it, as bands (Decision 0169-1): every
    /// banded property alike, so adding one adds no variant.
    Banded(Property, Bands),
}
