use crate::{Bands, PerceivedColour};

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
    /// How hard something is, as the bands of the hardness scale the sense placed it in.
    Hardness(Bands),
    /// How rough, as the bands from smooth (0) to rough (1) the sense placed it in.
    Roughness(Bands),
    /// How coarse its grain, as the bands from fine (0) to coarse (1).
    Coarseness(Bands),
    /// How slippery, as the bands from grippy (0) to slick (1).
    Slipperiness(Bands),
}
