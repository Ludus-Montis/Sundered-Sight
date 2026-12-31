//! How the probe words a reading perception sent (spec 0130, 3b.3b; Decisions 0130-7,
//! 0130-10, 0130-11): what the sense that first made a surface out takes it to be, then on a
//! line of its own, only where a later sense found another kind, what that found; nothing else.
//! A guess by a named kind's name ("looks like stone", "feels like stone"), an unnamed one by
//! what set it apart and the named kind it is grouped under ("looks like soft, smooth rock"),
//! else described ("looks soft and smooth"); with no guess, what was made out ("looks hard,
//! rough, fine and grippy"); a look's lightness leads where it is well off the middle ("looks
//! like white stone"). What a later sense found, in the past: "felt like stone", or by what
//! set it apart, "felt soft and smooth". What else it could be, and how each sense knows it,
//! wait for a view of what is known (#154). It words what perception decided, and decides
//! nothing itself.
//!
//! Watched (#153): how what the character knows reaches the player; names (#149) and
//! languages (#148) will come through here.
//!
//! Each property is worded by the middle of its bands (3b.3a settled point 2): hardness is
//! "soft", "firm" or "hard" (below 0.3, below 0.55, else); roughness, coarseness and
//! slipperiness each one of two words, by whether the middle is below or above 0.5, and left
//! out at exactly 0.5, where the bands were blurred across it.

use form::{Bands, Feature, PerceivedColour, SenseKind};
use view::{Guess, KnownFeature, KnownKind, Reading};

/// How `reading` is worded for the player: its guess, then on a new line what a later sense
/// found, if that is another kind; "nothing made out" when it says nothing.
///
/// Cost: a few small allocations, only when a ping reads.
pub fn worded(reading: &Reading) -> String {
    // A guess with nothing to word it by is described as a reading with none is.
    let first = reading
        .guess
        .as_ref()
        .map(|guess| guess_worded(guess, reading.broader.as_ref(), lightness_of(reading)))
        .filter(|worded| !worded.is_empty())
        .unwrap_or_else(|| features_worded(&reading.features));
    let later = reading
        .found
        .as_ref()
        .filter(|found| differs(reading.guess.as_ref(), found))
        .map(found_worded)
        .filter(|worded| !worded.is_empty());
    match (first.is_empty(), later) {
        (true, None) => "nothing made out".to_owned(),
        (true, Some(later)) => later,
        (false, None) => first,
        (false, Some(later)) => format!("{first}\n{later}"),
    }
}

/// Whether `found` is news against `guess` (Decision 0130-11): another kind, or no guess.
fn differs(guess: Option<&Guess>, found: &Guess) -> bool {
    guess.is_none_or(|guess| guess.kind.id != found.kind.id)
}

/// A guess, asserted: "looks" by sight, "feels" by touch; like a named kind or like an unnamed
/// one under the named kind `broader`; else described by what set it apart; empty when nothing
/// set it apart either. A look's `light`ness leads by sight (Decision 0130-8): touch doesn't
/// make out colour.
fn guess_worded(guess: &Guess, broader: Option<&KnownKind>, light: Option<&'static str>) -> String {
    let (verb, light) = match guess.by {
        SenseKind::Sight => ("looks", light),
        SenseKind::Touch => ("feels", None),
    };
    let kind = &guess.kind;
    let apart = light
        .into_iter()
        .chain(apart_words(kind))
        .collect::<Vec<_>>();
    match (&kind.name, broader.and_then(|kind| kind.name.as_ref())) {
        (Some(name), _) => match light {
            Some(light) => format!("{verb} like {light} {name}"),
            None => format!("{verb} like {name}"),
        },
        (None, Some(broader)) if !apart.is_empty() => {
            format!("{verb} like {} {broader}", apart.join(", "))
        }
        (None, _) if !apart.is_empty() => format!("{verb} {}", listed(&apart)),
        (None, _) => String::new(),
    }
}

/// What a later sense found, in the past: "felt" by touch, "looked" by sight; like a named kind,
/// else what set it apart ("felt soft and smooth"); empty when nothing set it apart.
fn found_worded(found: &Guess) -> String {
    let verb = match found.by {
        SenseKind::Sight => "looked",
        SenseKind::Touch => "felt",
    };
    if let Some(name) = &found.kind.name {
        return format!("{verb} like {name}");
    }
    let apart = apart_words(&found.kind).collect::<Vec<_>>();
    if apart.is_empty() {
        String::new()
    } else {
        format!("{verb} {}", listed(&apart))
    }
}

/// The words for what set `kind` apart.
fn apart_words(kind: &KnownKind) -> impl Iterator<Item = &'static str> + '_ {
    kind.apart.iter().filter_map(|&feature| word_for(feature))
}

/// What was made out, each run of features made out by the same senses under its own verb:
/// "looks hard and rough", "looks hard, feels soft", "looks and feels hard"; empty for none.
fn features_worded(features: &[KnownFeature]) -> String {
    let mut runs: Vec<(String, Vec<&'static str>)> = Vec::new();
    for known in features {
        let Some(word) = word_for(known.feature) else {
            continue;
        };
        let verb = verb_for(&known.by);
        match runs.last_mut() {
            Some((last, words)) if *last == verb => words.push(word),
            _ => runs.push((verb, vec![word])),
        }
    }
    let worded = runs
        .iter()
        .map(|(verb, words)| format!("{verb} {}", listed(words)))
        .collect::<Vec<_>>();
    worded.join(", ")
}

/// `words` as a list: "a", "a and b", "a, b and c".
fn listed(words: &[&str]) -> String {
    match words.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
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

/// The lightness word for what sight made out in `reading`, if any.
fn lightness_of(reading: &Reading) -> Option<&'static str> {
    reading
        .features
        .iter()
        .find_map(|known| match known.feature {
            Feature::Colour(colour) => lightness(colour),
            Feature::Hardness(_)
            | Feature::Roughness(_)
            | Feature::Coarseness(_)
            | Feature::Slipperiness(_) => None,
        })
}

/// "white" at an OKLab lightness of 0.9 or more, "dark" at 0.4 or less, nothing between
/// (Decision 0130-8): grey stone gets no word, chalk "white".
fn lightness(colour: PerceivedColour) -> Option<&'static str> {
    let [lightness, _, _] = colour.oklab();
    if lightness >= 0.9 {
        Some("white")
    } else if lightness <= 0.4 {
        Some("dark")
    } else {
        None
    }
}

/// The word for one feature: a colour by its lightness, a banded property by its middle;
/// `None` for a colour near the middle, or a middle exactly between two words.
fn word_for(feature: Feature) -> Option<&'static str> {
    match feature {
        Feature::Colour(colour) => lightness(colour),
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
