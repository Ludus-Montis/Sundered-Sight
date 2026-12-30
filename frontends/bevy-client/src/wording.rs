//! How the probe lays out a reading perception sent (spec 0130, 3b.3b; Decision 0130-5 point
//! 9): the overall belief, "{how} {guess}; could be {others}", its most specific kinds only.
//! What each sense made out, and the broader kind, wait for a view of what is known (3b.3b
//! settled point 11, #154), except where nothing known fits: then what was made out is all
//! there is to say, "nothing known looks like this ({features})". It words what perception
//! decided, and decides nothing itself.
//!
//! Watched (#153): how what the character knows reaches the player; names (#149) and
//! languages (#148) will come through here.
//!
//! Each property is worded by the middle of its bands (3b.3a settled point 2): hardness is
//! "soft", "firm" or "hard" (below 0.3, below 0.55, else); roughness, coarseness and
//! slipperiness each one of two words, by whether the middle is below or above 0.5, and left
//! out at exactly 0.5, where the bands were blurred across it.

use form::{Bands, Feature, SenseKind};
use view::{Guess, KnownFeature, KnownKind, Reading};

/// What stands for the guess when there is none.
const UNKNOWN: &str = "nothing known looks like this";

/// How `reading` is laid out for the player; "nothing made out" when it holds nothing.
///
/// Cost: a few small allocations, only when a ping reads.
pub fn worded(reading: &Reading) -> String {
    let features = features_worded(&reading.features);
    let others = reading.others.iter().map(kind_worded).collect::<Vec<_>>();
    if reading.guess.is_none() && features.is_empty() && others.is_empty() {
        return "nothing made out".to_owned();
    }
    let mut worded = match &reading.guess {
        Some(guess) => guess_worded(guess),
        None if features.is_empty() => UNKNOWN.to_owned(),
        None => format!("{UNKNOWN} ({features})"),
    };
    if !others.is_empty() {
        worded = format!("{worded}; could be {}", others.join(" or "));
    }
    worded
}

/// A guess: "feels like" its kind where touch says so here, else "looks like" it, by sight or
/// by what was felt nearby. Wording how it is known in more detail waits (#153).
fn guess_worded(guess: &Guess) -> String {
    let how = match (guess.by, guess.nearby) {
        (SenseKind::Touch, false) => "feels like",
        (SenseKind::Sight, _) | (SenseKind::Touch, true) => "looks like",
    };
    format!("{how} {}", kind_worded(&guess.kind))
}

/// A kind: its name; else, for one touch taught, what set it apart ("the soft, smooth
/// stuff").
fn kind_worded(kind: &KnownKind) -> String {
    if let Some(name) = &kind.name {
        return name.clone();
    }
    let words = kind
        .apart
        .iter()
        .filter_map(|&feature| word_for(feature))
        .collect::<Vec<_>>();
    if words.is_empty() {
        "something unnamed".to_owned()
    } else {
        format!("the {} stuff", words.join(", "))
    }
}

/// Each feature with a word, in order, its verb said again only where the senses change:
/// "looks hard, rough", "looks hard, feels soft", "looks and feels hard".
fn features_worded(features: &[KnownFeature]) -> String {
    let mut parts = Vec::new();
    let mut last_verb = None;
    for known in features {
        let Some(word) = word_for(known.feature) else {
            continue;
        };
        let verb = verb_for(&known.by);
        if last_verb.as_ref() == Some(&verb) {
            parts.push(word.to_owned());
        } else {
            parts.push(format!("{verb} {word}"));
            last_verb = Some(verb);
        }
    }
    parts.join(", ")
}

/// The verb for what `by` made out: "looks" by sight, "feels" by touch, joined by "and".
fn verb_for(by: &[SenseKind]) -> String {
    let verbs = by
        .iter()
        .map(|sense| match sense {
            SenseKind::Sight => "looks",
            SenseKind::Touch => "feels",
        })
        .collect::<Vec<_>>();
    verbs.join(" and ")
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
