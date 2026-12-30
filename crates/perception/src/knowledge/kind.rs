use form::{Bands, Feature, Property, SenseKind};

use crate::Range;

/// One kind as perception holds it (Decision 0130-5 points 1 and 3): its word, its broader
/// kind, the ranges it allows, and, if touch taught it, what set it apart.
#[derive(Clone, Debug)]
pub(crate) struct Kind {
    /// The character's word for it; `None` until it is named.
    pub(crate) name: Option<String>,
    /// The index of the kind it is a kind of.
    pub(crate) broader: Option<usize>,
    /// What set it apart when it was learned; empty for a kind from the background.
    pub(crate) apart: Vec<Feature>,
    /// The ranges it allows for every sense.
    every: Vec<(Property, Range)>,
    /// The ranges it allows for one sense, in place of `every`'s.
    by_sense: Vec<(SenseKind, Property, Range)>,
}

impl Kind {
    /// A kind named `name`, under `broader`, allowing `every` and `by_sense`.
    pub(crate) fn new(
        name: Option<String>,
        broader: Option<usize>,
        every: Vec<(Property, Range)>,
        by_sense: Vec<(SenseKind, Property, Range)>,
    ) -> Self {
        Self {
            name,
            broader,
            apart: Vec::new(),
            every,
            by_sense,
        }
    }

    /// Whether everything `sense` made out of it, `features`, fits the ranges it allows that
    /// sense (spec 0130, 3b.3b settled point 4); a property it doesn't describe fits anything.
    ///
    /// Cost: O(f · r) in f features and r ranges, both a handful.
    pub(crate) fn fits(&self, sense: SenseKind, features: &[Feature]) -> bool {
        features
            .iter()
            .all(|&feature| self.fits_one(sense, feature))
    }

    /// Whether `feature`, as `sense` made it out, fits the range allowed it.
    pub(crate) fn fits_one(&self, sense: SenseKind, feature: Feature) -> bool {
        banded(feature).is_none_or(|(property, bands)| {
            self.range(sense, property)
                .is_none_or(|range| bands.fits(range.from(), range.to()))
        })
    }

    /// The range allowed `property` as `sense` makes it out, if it describes it.
    fn range(&self, sense: SenseKind, property: Property) -> Option<Range> {
        let own = self
            .by_sense
            .iter()
            .find(|(s, p, _)| *s == sense && *p == property);
        let every = || self.every.iter().find(|(p, _)| *p == property);
        own.map(|&(_, _, range)| range)
            .or_else(|| every().map(|&(_, range)| range))
    }
}

/// The property `feature` places on a scale, and where; `None` for a colour.
pub(crate) fn banded(feature: Feature) -> Option<(Property, Bands)> {
    match feature {
        Feature::Colour(_) => None,
        Feature::Hardness(bands) => Some((Property::Hardness, bands)),
        Feature::Roughness(bands) => Some((Property::Roughness, bands)),
        Feature::Coarseness(bands) => Some((Property::Coarseness, bands)),
        Feature::Slipperiness(bands) => Some((Property::Slipperiness, bands)),
    }
}
