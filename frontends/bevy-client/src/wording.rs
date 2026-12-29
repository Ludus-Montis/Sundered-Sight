//! THROWAWAY until 3b.3b: perception sends readings, and this wording of bands goes.
//!
//! How the probe words what it reads (spec 0130, 3b.3a settled point 2): each property by
//! the middle of its bands. Hardness is "soft", "firm" or "hard" (below 0.3, below 0.55,
//! else); roughness, coarseness and slipperiness each one of two words, by whether the middle
//! is below or above 0.5, and left out at exactly 0.5, where the bands were blurred across it.

use form::{Bands, Feature, SenseKind};
use view::KnownFeature;

/// How a patch is worded: by how its first feature is known ("felt" by touch, "looks" by
/// sight), then a word for each property held; "felt nothing" with none.
pub fn patch_reading(features: &[KnownFeature]) -> String {
    let how = features.first().map_or(SenseKind::Touch, |known| known.by);
    let words = words_for(features.iter().map(|known| known.feature));
    if words.is_empty() {
        return "felt nothing".to_owned();
    }
    let verb = match how {
        SenseKind::Touch => "felt",
        SenseKind::Sight => "looks",
    };
    format!("{verb} {}", words.join(", "))
}

/// How a look is worded, from the features of a palette entry: "looks" and a word for each
/// property, its colour left unworded; "nothing made out" with none.
pub fn look_reading(features: &[Feature]) -> String {
    let words = words_for(features.iter().copied());
    if words.is_empty() {
        return "nothing made out".to_owned();
    }
    format!("looks {}", words.join(", "))
}

/// A word for each feature that has one, in order.
///
/// Cost: one small allocation, at most one word a feature; only when a ping reads.
fn words_for(features: impl Iterator<Item = Feature>) -> Vec<&'static str> {
    features.filter_map(word_for).collect()
}

/// The word for one feature, or `None` for a colour or a middle exactly between two words.
fn word_for(feature: Feature) -> Option<&'static str> {
    match feature {
        Feature::Colour(_) => None,
        Feature::Hardness(bands) => Some(hardness_word(bands.middle())),
        Feature::Roughness(bands) => either(bands, "smooth", "rough"),
        Feature::Coarseness(bands) => either(bands, "fine", "coarse"),
        Feature::Slipperiness(bands) => either(bands, "grippy", "slick"),
    }
}

/// "soft", "firm" or "hard", by where the middle of the bands lies.
fn hardness_word(middle: f64) -> &'static str {
    if middle < 0.3 {
        "soft"
    } else if middle < 0.55 {
        "firm"
    } else {
        "hard"
    }
}

/// `low` below the middle of the range, `high` above it, nothing at it.
fn either(bands: Bands, low: &'static str, high: &'static str) -> Option<&'static str> {
    let middle = bands.middle();
    if middle < 0.5 {
        Some(low)
    } else if middle > 0.5 {
        Some(high)
    } else {
        None
    }
}
