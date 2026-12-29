use super::{Fraction, Hardness};

/// How a surface feels, or looks as if it would: everything touch reads, and sight reads as
/// it appears (Decisions 0094-3, 0130-4). Plain data: each field's type holds its own range.
/// Only what a material always is belongs here; what the surroundings change, such as
/// wetness, does not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Feel {
    /// How hard, on the authored scale from 0 to 10.
    pub hardness: Hardness,
    /// Smooth (0) to rough (1).
    pub roughness: Fraction,
    /// Fine grain (0) to coarse (1).
    pub coarseness: Fraction,
    /// Grippy (0) to slick (1).
    pub slipperiness: Fraction,
}
