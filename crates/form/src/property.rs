/// A banded property: which scale a sense places something on, and a kind's range describes
/// (Decisions 0130-5, 0169-1). The one list of them: [`Property::ALL`] holds every one, in
/// this order, so code that treats them alike loops over it, and code that words, draws or
/// samples each one matches over it without a wildcard. Colour is a feature but no property
/// here; a range over it waits until a kind needs one (spec 0130, 3b.3b settled point 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

impl Property {
    /// Every property, in order.
    pub const ALL: [Property; 4] = [
        Property::Hardness,
        Property::Roughness,
        Property::Coarseness,
        Property::Slipperiness,
    ];
}

#[cfg(test)]
#[path = "property.tests.rs"]
mod tests;
