//! How the probe words a reading perception sent (spec 0130, 3b.3b; Decisions 0130-7,
//! 0130-10 to 0130-12). Where no later sense disputes the guess of the sense that first made a
//! surface out, the kind alone: "stone", "earth", and by sight a look's lightness where it is
//! well off the middle, "white stone". Where a later sense found another kind, both, each with
//! its verb on a line of its own: "looks like white stone", then "felt soft and smooth". A
//! named kind by its name; an unnamed one by what set it apart and the named kind it is grouped
//! under ("soft, smooth rock"), else by what set it apart ("soft and smooth"); with no guess,
//! what was made out, under each sense's verb ("looks hard, rough, fine and grippy"). What else
//! it could be, and how each sense knows it, wait for a view of what is known (#154). It words
//! what perception decided, and decides nothing itself.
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

/// How `reading` is worded for the player: its guess alone, or where a later sense found
/// another kind, both with their verbs on lines of their own; "nothing made out" when it says
/// nothing.
///
/// Cost: a few small allocations, only when a ping reads.
pub fn worded(reading: &Reading) -> String {
    let later = reading
        .found
        .as_ref()
        .filter(|found| differs(reading.guess.as_ref(), found))
        .map(|found| with_verb(past(found.by), phrase(&found.kind, None, None)))
        .filter(|worded| !worded.is_empty());
    // A guess with nothing to word it by is described as a reading with none is.
    let first = reading
        .guess
        .as_ref()
        .map(|guess| {
            let light = match guess.by {
                SenseKind::Sight => lightness_of(reading),
                SenseKind::Touch => None,
            };
            let phrase = phrase(&guess.kind, reading.broader.as_ref(), light);
            if later.is_some() {
                with_verb(present(guess.by), phrase)
            } else {
                phrase.text
            }
        })
        .filter(|worded| !worded.is_empty())
        .unwrap_or_else(|| features_worded(&reading.features));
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

/// A kind as the ping words it, and whether that is a noun ("stone", "soft, smooth rock") or
/// only what set it apart ("soft and smooth").
struct Phrase {
    text: String,
    noun: bool,
}

/// `kind`, `light` leading where sight made one out (Decision 0130-8): by its name; unnamed,
/// by what set it apart and the named kind `broader`; else by what set it apart alone, empty
/// when nothing did.
fn phrase(kind: &KnownKind, broader: Option<&KnownKind>, light: Option<&'static str>) -> Phrase {
    let apart = light
        .into_iter()
        .chain(apart_words(kind))
        .collect::<Vec<_>>();
    match (&kind.name, broader.and_then(|kind| kind.name.as_ref())) {
        (Some(name), _) => Phrase {
            text: light.map_or_else(|| name.clone(), |light| format!("{light} {name}")),
            noun: true,
        },
        (None, Some(broader)) if !apart.is_empty() => Phrase {
            text: format!("{} {broader}", apart.join(", ")),
            noun: true,
        },
        (None, _) => Phrase {
            text: listed(&apart),
            noun: false,
        },
    }
}

/// `phrase` under `verb`: "looks like stone" for a noun, "felt soft and smooth" for what set a
/// kind apart; empty for an empty phrase.
fn with_verb(verb: &str, phrase: Phrase) -> String {
    match (phrase.text.is_empty(), phrase.noun) {
        (true, _) => String::new(),
        (false, true) => format!("{verb} like {}", phrase.text),
        (false, false) => format!("{verb} {}", phrase.text),
    }
}

/// The verb for a guess by `sense`.
fn present(sense: SenseKind) -> &'static str {
    match sense {
        SenseKind::Sight => "looks",
        SenseKind::Touch => "feels",
    }
}

/// The verb for what a later `sense` found.
fn past(sense: SenseKind) -> &'static str {
    match sense {
        SenseKind::Sight => "looked",
        SenseKind::Touch => "felt",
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
    let verbs = by.iter().map(|&sense| present(sense)).collect::<Vec<_>>();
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
