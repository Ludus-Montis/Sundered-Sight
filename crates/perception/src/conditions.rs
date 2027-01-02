//! What a sense made something out under, and how each sense ranks it (Decision 0169-2): a
//! sense's finding on a look is kept until it makes the look out under better conditions.

use form::SenseKind;

use crate::{knowledge::kind::banded, made_out::MadeOut};

/// What a sense made something out under, as far as perception can tell from what it made out:
/// how finely, today; light and the body part that touched later (#168, #141).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Conditions {
    /// The narrowest band it placed any property in, as a share of the scale: the finer its
    /// acuity, the narrower. Bands are kept in lowest terms, so a band count can't say this;
    /// the band's width can. 1 for nothing placed.
    finest: f64,
}

impl Conditions {
    /// The conditions `made` was made out under.
    ///
    /// Cost: O(f) in its f features, a handful.
    pub(crate) fn of(made: MadeOut<'_>) -> Conditions {
        let finest = made
            .features
            .iter()
            .filter_map(|&feature| banded(feature))
            .map(|(_, bands)| bands.to() - bands.from())
            .fold(1.0, f64::min);
        Conditions { finest }
    }
}

/// How each sense ranks the conditions it made something out under: the one place a sense's
/// "better" lives, which every sense must have.
pub(crate) trait CompareConditions {
    /// Whether `new` beats `held`. A tie doesn't, so a finding already held stays.
    fn better(self, new: Conditions, held: Conditions) -> bool;
}

impl CompareConditions for SenseKind {
    #[expect(
        clippy::match_same_arms,
        reason = "alike today, each sense's rule grows apart: light for sight (#168), the \
                  touching part for touch (#141)"
    )]
    fn better(self, new: Conditions, held: Conditions) -> bool {
        match self {
            // Light folds in here with #168: bright beats shade, then acuity.
            SenseKind::Sight => new.finest < held.finest,
            // The touching part folds in here with #141: the hand beats the body.
            SenseKind::Touch => new.finest < held.finest,
            // Distance and noise fold in here once a sense reports it (#179).
            SenseKind::Echolocation => new.finest < held.finest,
            // Exact for now (Decision 0184-14); numbness folds in here with #223's injuries.
            SenseKind::Body => new.finest < held.finest,
        }
    }
}

#[cfg(test)]
#[path = "conditions.tests.rs"]
mod tests;
