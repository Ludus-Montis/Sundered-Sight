use form::{Feature, Property};
use view::KnownFeature;

use crate::{knowledge::kind::banded, made_out::MadeOut};

/// What each sense in `made_out` made out of one surface, in the order they made it out, as a
/// reading holds it (spec 0130, 3b.3b settled point 6): in property order, the earlier sense
/// first within one. Where senses agree, their bands fitting each other, one feature names
/// both and keeps the narrower bands, the earlier sense's on a tie; where they disagree, each
/// keeps its own.
///
/// Cost: O(f log f) to order f features, a handful, and one allocation.
pub(crate) fn fold(made_out: &[MadeOut<'_>]) -> Vec<KnownFeature> {
    let mut each = made_out
        .iter()
        .flat_map(|made| made.features.iter().map(|&feature| (feature, made.by)))
        .collect::<Vec<_>>();
    each.sort_by_key(|(feature, _)| order(*feature)); // stable: the earlier sense stays first
    let mut folded: Vec<KnownFeature> = Vec::with_capacity(each.len());
    for (feature, by) in each {
        match folded.last_mut() {
            Some(last) if agree(last.feature, feature) => {
                last.feature = narrower(last.feature, feature);
                last.by.push(by);
            }
            _ => folded.push(KnownFeature {
                feature,
                by: vec![by],
            }),
        }
    }
    folded
}

/// Where a feature comes in a reading: colour first, then each property in [`Property`]'s
/// order (Decision 0169-1).
fn order(feature: Feature) -> Option<Property> {
    match feature {
        Feature::Colour(_) => None,
        Feature::Banded(property, _) => Some(property),
    }
}

/// Whether `a` and `b` are of one property and agree: colours alike, or bands fitting each
/// other.
fn agree(a: Feature, b: Feature) -> bool {
    match (banded(a), banded(b)) {
        (Some((property_a, bands_a)), Some((property_b, bands_b))) => {
            property_a == property_b && bands_a.fits(bands_b.from(), bands_b.to())
        }
        (None, None) => a == b,
        _ => false,
    }
}

/// The one of `kept` and `other` placed in narrower bands; `kept` on a tie.
fn narrower(kept: Feature, other: Feature) -> Feature {
    let width = |feature| banded(feature).map_or(f64::INFINITY, |(_, b)| b.to() - b.from());
    if width(other) < width(kept) {
        other
    } else {
        kept
    }
}

#[cfg(test)]
#[path = "fold.tests.rs"]
mod tests;
