use super::Fraction;

/// How a surface feels, or looks as if it would, along three axes, each from 0 to 1
/// (Decision 0130-4). Plain data: each `Fraction` holds its own range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Texture {
    /// Smooth (0) to rough (1).
    pub roughness: Fraction,
    /// Fine grain (0) to coarse (1).
    pub coarseness: Fraction,
    /// Grippy (0) to slick (1).
    pub slipperiness: Fraction,
}
