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

    /// Whether it states any range: a category may not (Decision 0169-4).
    pub(crate) fn states_ranges(&self) -> bool {
        !self.every.is_empty() || !self.by_sense.is_empty()
    }

    /// The range it states for `property` as `sense` makes it out, if it describes it; a
    /// category's is what its kinds span ([`Knowledge::fit`](crate::Knowledge)).
    pub(crate) fn range(&self, sense: SenseKind, property: Property) -> Option<Range> {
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
        Feature::Banded(property, bands) => Some((property, bands)),
    }
}
