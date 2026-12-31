/// A banded property a kind's range can describe (Decision 0130-5): which scale a range is
/// on. Colour is a feature but no property here; a range over it waits until a kind needs one
/// (spec 0130, 3b.3b settled point 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Property {
    /// How hard, on the hardness scale.
    Hardness,
    /// Smooth to rough.
    Roughness,
    /// Fine to coarse grain.
    Coarseness,
    /// Grippy to slick.
    Slipperiness,
}
