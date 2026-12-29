use crate::{Bands, PerceivedColour};

/// A cue a sense reports of what it perceives, never an interpretation of it (Decisions
/// 0021-1, 0094-1). Each sense reports only the kinds it can reach: sight, colour; touch,
/// hardness (Decision 0130-3).
/// Kept in `form` beside the palette that lists features (Decision 0110-1); `observation`
/// re-exports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    /// A colour, as the sense made it out.
    Colour(PerceivedColour),
    /// How hard something is, as the bands of the hardness scale the sense placed it in.
    Hardness(Bands),
}
