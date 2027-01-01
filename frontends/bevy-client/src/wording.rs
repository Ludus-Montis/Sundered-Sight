//! How the probe words a reading perception sent (spec 0130, 3b.3b; Decisions 0130-7,
//! 0130-10 to 0130-13). Where no later sense disputes the guess of the sense that first made a
//! surface out, the kind alone: "stone", "earth", and by sight the look's colour, "light grey
//! stone". Where a later sense found another kind, both, each with its verb on a line of its
//! own: "looks like white stone", then "felt soft and smooth". Words come in English order:
//! physical qualities, then colour, then the kind ("soft, smooth white rock"). A named kind by
//! its name; an unnamed one under the named kind it is grouped under, else by its words alone
//! ("soft and smooth"); with no guess, what was made out, under each sense's verb ("looks
//! white, hard, rough, fine and grippy"). What else it could be, and how each sense knows it,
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

use form::{Bands, Feature, Property, SenseKind};
use view::{Guess, KnownFeature, KnownKind, Reading};

use crate::colour_name::colour_name;

/// How `reading` is worded for the player: its guess alone, or where a later sense found
/// another kind, both with their verbs on lines of their own; "nothing made out" when it says
/// nothing.
///
/// Cost: a few small allocations, only when a ping reads.
pub fn worded(reading: &Reading) -> String {
    // One line for each later sense that found another kind, in sense order (Decision 0169-2).
    let later = reading
        .found
        .iter()
        .filter(|&(_, kind)| differs(reading.guess.as_ref(), kind))
        .map(|(&sense, kind)| with_verb(sense.past(), phrase(kind, None, None)))
        .filter(|worded| !worded.is_empty())
        .collect::<Vec<_>>();
    // A guess with nothing to word it by is described as a reading with none is.
    let first = reading
        .guess
        .as_ref()
        .map(|guess| {
            let colour = colour_of(reading, guess.by);
            let phrase = phrase(&guess.kind, reading.broader.as_ref(), colour);
            if later.is_empty() {
                phrase.text
            } else {
                with_verb(guess.by.present(), phrase)
            }
        })
        .filter(|worded| !worded.is_empty())
        .unwrap_or_else(|| features_worded(&reading.features));
    let lines = [first]
        .into_iter()
        .chain(later)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>();
    if lines.is_empty() {
        "nothing made out".to_owned()
    } else {
        lines.join("\n")
    }
}

/// Whether a later sense's finding, `found`, is news against `guess` (Decision 0130-11):
/// another kind, or no guess.
fn differs(guess: Option<&Guess>, found: &KnownKind) -> bool {
    guess.is_none_or(|guess| guess.kind.id != found.id)
}

/// A kind as the ping words it, and whether that is a noun ("stone", "soft, smooth rock") or
/// only what set it apart ("soft and smooth").
struct Phrase {
    text: String,
    noun: bool,
}

/// `kind`, its words in English order (Decision 0130-13): what set it apart, a physical
/// quality, then `colour` where the guessing sense made one out, then the noun. By its name; unnamed, by the
/// named kind `broader`; else by its words alone, listed ("soft, smooth and white"), empty when
/// it has none.
fn phrase(kind: &KnownKind, broader: Option<&KnownKind>, colour: Option<String>) -> Phrase {
    let qualities = apart_words(kind).collect::<Vec<_>>();
    let words = attributive(&qualities, colour.as_deref());
    match (&kind.name, broader.and_then(|kind| kind.name.as_ref())) {
        (Some(noun), _) => noun_phrase(words, noun),
        (None, Some(noun)) if !words.is_empty() => noun_phrase(words, noun),
        (None, _) => Phrase {
            text: listed(
                &qualities
                    .into_iter()
                    .map(str::to_owned)
                    .chain(colour)
                    .collect::<Vec<_>>(),
            ),
            noun: false,
        },
    }
}

/// `qualities` then `colour`, before a noun: words of one category joined by commas, the
/// categories by a space ("soft, smooth white").
fn attributive(qualities: &[&str], colour: Option<&str>) -> String {
    let qualities = qualities.join(", ");
    [qualities.as_str(), colour.unwrap_or_default()]
        .into_iter()
        .filter(|words| !words.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// `noun`, after `words` if any.
fn noun_phrase(words: String, noun: &str) -> Phrase {
    let text = if words.is_empty() {
        noun.to_owned()
    } else {
        format!("{words} {noun}")
    };
    Phrase { text, noun: true }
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

/// How the client words a sense: in English today, by language later (#148). The one place
/// a sense is worded, kept in the client so `form`'s `SenseKind` carries no words.
trait SenseWords {
    /// The verb for what it takes something to be: "looks", "feels".
    fn present(self) -> &'static str;
    /// The verb for what it found: "looked", "felt".
    fn past(self) -> &'static str;
}

impl SenseWords for SenseKind {
    fn present(self) -> &'static str {
        match self {
            SenseKind::Sight => "looks",
            SenseKind::Touch => "feels",
            SenseKind::Echolocation => "echoes",
            SenseKind::Body => "feels itself",
        }
    }

    fn past(self) -> &'static str {
        match self {
            SenseKind::Sight => "looked",
            SenseKind::Touch => "felt",
            SenseKind::Echolocation => "echoed",
            SenseKind::Body => "felt itself",
        }
    }
}

/// The words for what set `kind` apart: banded properties, physical qualities.
fn apart_words(kind: &KnownKind) -> impl Iterator<Item = &'static str> + '_ {
    kind.apart
        .iter()
        .filter_map(|&feature| quality_word(feature))
}

/// What was made out, each run of features made out by the same senses under its own verb:
/// "looks hard and rough", "looks hard, feels soft", "looks and feels hard"; empty for none.
fn features_worded(features: &[KnownFeature]) -> String {
    let mut runs: Vec<(String, Vec<String>)> = Vec::new();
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
fn listed<S: AsRef<str>>(words: &[S]) -> String {
    let words = words.iter().map(AsRef::as_ref).collect::<Vec<_>>();
    match words.split_last() {
        None => String::new(),
        Some((last, [])) => (*last).to_owned(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// The verb for what `by` made out: "looks" by sight, "feels" by touch, joined by "and".
fn verb_for(by: &[SenseKind]) -> String {
    let verbs = by.iter().map(|&sense| sense.present()).collect::<Vec<_>>();
    verbs.join(" and ")
}

/// The name of the colour `sense` made out in `reading`, if it made one out (Decision
/// 0130-13): whichever sense made the guess, never assuming which senses see colour.
fn colour_of(reading: &Reading, sense: SenseKind) -> Option<String> {
    reading
        .features
        .iter()
        .filter(|known| known.by.contains(&sense))
        .find_map(|known| match known.feature {
            Feature::Colour(colour) => Some(colour_name(colour)),
            Feature::Banded(..) => None,
        })
}

/// The word for one feature: a colour by its name, a banded property as [`quality_word`]
/// says.
fn word_for(feature: Feature) -> Option<String> {
    match feature {
        Feature::Colour(colour) => Some(colour_name(colour)),
        banded => quality_word(banded).map(str::to_owned),
    }
}

/// The word for a banded property, a physical quality, by the middle of its bands; `None` for
/// a colour, or a middle exactly between two words.
fn quality_word(feature: Feature) -> Option<&'static str> {
    match feature {
        Feature::Colour(_) => None,
        Feature::Banded(property, bands) => property_word(property, bands),
    }
}

/// The word for where `bands` place something on `property`'s scale: the one place each
/// property is worded (Decision 0169-1).
fn property_word(property: Property, bands: Bands) -> Option<&'static str> {
    match property {
        Property::Hardness => Some(hardness_word(bands.middle())),
        Property::Roughness => either(bands, "smooth", "rough"),
        Property::Coarseness => either(bands, "fine", "coarse"),
        Property::Slipperiness => either(bands, "grippy", "slick"),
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
