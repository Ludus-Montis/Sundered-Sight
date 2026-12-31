//! How the probe words a reading perception sent (spec 0130, 3b.3b; Decisions 0130-7,
//! 0130-10): what sight takes a surface to be, then on a line of its own what touch found it to
//! be, and nothing else. A guess by a named kind's name ("looks like stone"), an unnamed one by
//! what set it apart and the named kind it is grouped under ("looks like soft, smooth rock"),
//! else described ("looks soft and smooth"); with no guess, what was made out ("looks hard,
//! rough, fine and grippy"); a look's lightness leads where it is well off the middle ("looks
//! like white stone"). What was felt by a named kind's name ("felt like stone"), else by what
//! set it apart ("felt soft and smooth"). What else it could be, and how each sense knows it,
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
use view::{KnownFeature, KnownKind, Reading};

/// How `reading` is worded for the player: what is seen, then on a new line what was felt;
/// "nothing made out" when it says nothing.
///
/// Cost: a few small allocations, only when a ping reads.
pub fn worded(reading: &Reading) -> String {
    // A guess with nothing to word it by is described as a reading with none is.
    let seen = reading
        .guess
        .as_ref()
        .map(|kind| guess_worded(kind, reading.broader.as_ref(), lightness_of(reading)))
        .filter(|worded| !worded.is_empty())
        .unwrap_or_else(|| features_worded(&reading.features));
    let felt = reading
        .felt
        .as_ref()
        .map(felt_worded)
        .filter(|worded| !worded.is_empty());
    match (seen.is_empty(), felt) {
        (true, None) => "nothing made out".to_owned(),
        (true, Some(felt)) => felt,
        (false, None) => seen,
        (false, Some(felt)) => format!("{seen}\n{felt}"),
    }
}

/// Sight's guess, `kind`, asserted: "looks like" a named kind, or an unnamed one under the
/// named kind `broader`; else described by what set it apart; empty when nothing set it apart
/// either. A look's `light`ness leads (Decision 0130-8).
fn guess_worded(
    kind: &KnownKind,
    broader: Option<&KnownKind>,
    light: Option<&'static str>,
) -> String {
    let apart = light
        .into_iter()
        .chain(apart_words(kind))
        .collect::<Vec<_>>();
    match (&kind.name, broader.and_then(|kind| kind.name.as_ref())) {
        (Some(name), _) => match light {
            Some(light) => format!("looks like {light} {name}"),
            None => format!("looks like {name}"),
        },
        (None, Some(broader)) if !apart.is_empty() => {
            format!("looks like {} {broader}", apart.join(", "))
        }
        (None, _) if !apart.is_empty() => format!("looks {}", listed(&apart)),
        (None, _) => String::new(),
    }
}

/// What touch found it to be, `kind`: "felt like" a named kind, else what set it apart ("felt
/// soft and smooth"); empty when nothing set it apart.
fn felt_worded(kind: &KnownKind) -> String {
    if let Some(name) = &kind.name {
        return format!("felt like {name}");
    }
    let apart = apart_words(kind).collect::<Vec<_>>();
    if apart.is_empty() {
        String::new()
    } else {
        format!("felt {}", listed(&apart))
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
