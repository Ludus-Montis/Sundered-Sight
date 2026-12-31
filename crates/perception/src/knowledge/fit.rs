//! How well a kind fits what was made out (Decision 0169-4; Decision 0023-2 point 1): what it
//! matches and what it contradicts, a category by what its kinds span.

use form::{Feature, Property, SenseKind};

use super::{Knowledge, kind::banded};
use crate::Range;

/// What a kind made of what a sense made out: how many features it matched and how many it
/// contradicted. A feature it doesn't describe, colour included, is neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fit {
    /// Features within what it allows.
    pub(crate) matched: usize,
    /// Features beyond what it allows.
    pub(crate) contradicted: usize,
}

impl Fit {
    /// Whether it is the kind: something made out matches it, and nothing contradicts it.
    pub(crate) fn is_match(self) -> bool {
        self.matched > 0 && self.contradicted == 0
    }

    /// Whether something made out rules it out.
    pub(crate) fn contradicts(self) -> bool {
        self.contradicted > 0
    }
}

impl Knowledge {
    /// How the kind at `kind` fits `features`, as `sense` made them out: a kind by its own
    /// ranges, a category by what the kinds under it span.
    ///
    /// Cost: O(n²) to find the kinds a category spans among n kinds, then O(f · s · r) over
    /// f features, s kinds spanned and r ranges each; all a handful, once per look or patch.
    pub(crate) fn fit(&self, kind: usize, sense: SenseKind, features: &[Feature]) -> Fit {
        let spanned = self.spanned_by(kind);
        features.iter().filter_map(|&feature| banded(feature)).fold(
            Fit::default(),
            |fit, (property, bands)| match self.span(&spanned, sense, property) {
                None => fit,
                Some(range) if bands.fits(range.from(), range.to()) => Fit {
                    matched: fit.matched + 1,
                    ..fit
                },
                Some(_) => Fit {
                    contradicted: fit.contradicted + 1,
                    ..fit
                },
            },
        )
    }

    /// Whether the kind at `kind` has kinds under it: a category.
    ///
    /// Cost: O(n) in n kinds.
    pub(crate) fn is_category(&self, kind: usize) -> bool {
        self.kinds.iter().any(|other| other.broader == Some(kind))
    }

    /// The kinds whose ranges `kind` allows: itself, or for a category, every kind under it,
    /// however deep, that isn't a category itself.
    ///
    /// Cost: O(n · (n + d)) in n kinds d deep.
    fn spanned_by(&self, kind: usize) -> Vec<usize> {
        if !self.is_category(kind) {
            return vec![kind];
        }
        (0..self.kinds.len())
            .filter(|&under| self.is_broader(kind, under) && !self.is_category(under))
            .collect()
    }

    /// What `spanned` allow of `property` as `sense` makes it out, together; `None` where any
    /// of them doesn't describe it, since then anything may lie within.
    fn span(&self, spanned: &[usize], sense: SenseKind, property: Property) -> Option<Range> {
        let mut ranges = spanned
            .iter()
            .map(|&at| self.kind(at).and_then(|kind| kind.range(sense, property)));
        let first = ranges.next()??;
        ranges.try_fold(first, |hull, range| Some(hull.hull(range?)))
    }
}
