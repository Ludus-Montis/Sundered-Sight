//! THROWAWAY until 3b.3b: perception sends readings, saying how each feature is known, and
//! this wording of bands goes.
//!
//! Watched (#153): how what the character knows reaches the player; it will need to work with
//! knowledge as readings grow.
//!
//! How the probe words what it reads (spec 0130, 3b.3a settled point 2): each property by
//! the middle of its bands. Hardness is "soft", "firm" or "hard" (below 0.3, below 0.55,
//! else); roughness, coarseness and slipperiness each one of two words, by whether the middle
//! is below or above 0.5, and left out at exactly 0.5, where the bands were blurred across it.

use form::{Bands, Feature, SenseKind};
use view::KnownFeature;

/// How whatever is held is worded, by whichever sense made it out: "felt" by touch, "looks"
/// by sight, from how its first feature is known, then a word for each property; its colour
/// isn't worded. "nothing made out" with nothing to word.
pub fn worded(features: &[KnownFeature]) -> String {
    let words = words_for(features.iter().map(|known| known.feature));
    let Some(how) = features
        .first()
        .map(|known| known.by)
        .filter(|_| !words.is_empty())
    else {
        return "nothing made out".to_owned();
    };
    let verb = match how {
        SenseKind::Touch => "felt",
        SenseKind::Sight => "looks",
    };
    format!("{verb} {}", words.join(", "))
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
