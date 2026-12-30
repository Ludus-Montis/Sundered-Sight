//! The readings perception sends (Decision 0130-5 point 9; spec 0130, 3b.3b settled point 9):
//! of a look, a patch and a stretch.

use form::{Feature, SenseKind};
use view::{Guess, KnownFeature, Reading};

use crate::{Knowledge, fold::fold, knowledge::kind::banded, looks::Look};

/// A look's reading: its guess by sight, its others, and its features as sight made them out.
pub(crate) fn of_look(knowledge: &Knowledge, look: &Look) -> Reading {
    let guess = look.guess.map(|kind| (kind, SenseKind::Sight, false));
    let features = fold(&look.features, &[]);
    let substance = banded_only(&look.features);
    reading(
        knowledge,
        guess,
        look.candidates().collect(),
        (features, substance),
    )
}

/// A patch's reading, felt as `felt` on `look`, and the kind it is taken to be: the first of
/// the look's candidates whose ranges for touch fit what was felt. With no look, only what was
/// felt.
pub(crate) fn of_patch(
    knowledge: &Knowledge,
    look: Option<&Look>,
    felt: &[Feature],
) -> (Reading, Option<usize>) {
    let Some(look) = look else {
        let made_out = (fold(&[], felt), banded_only(felt));
        return (reading(knowledge, None, Vec::new(), made_out), None);
    };
    let candidates = look.candidates().collect::<Vec<_>>();
    let taken = candidates.iter().copied().find(|&kind| {
        knowledge
            .kind(kind)
            .is_some_and(|kind| kind.fits(SenseKind::Touch, felt))
    });
    let guess = taken.map(|kind| (kind, SenseKind::Touch, false));
    let made_out = (fold(&look.features, felt), banded_only(felt));
    (reading(knowledge, guess, candidates, made_out), taken)
}

/// A stretch's reading, on `look`, guessed as `kind` by what was felt nearby, `felt`, which it
/// is taken to be like; the look's candidates are its others.
pub(crate) fn of_stretch(
    knowledge: &Knowledge,
    look: &Look,
    (kind, felt): (usize, &[Feature]),
) -> Reading {
    let mut candidates = vec![kind];
    candidates.extend(look.candidates().filter(|&other| other != kind));
    let made_out = (fold(&look.features, &[]), banded_only(felt));
    let guess = Some((kind, SenseKind::Touch, true));
    reading(knowledge, guess, candidates, made_out)
}

/// A reading of `features`, taken to be like `substance`, guessed as `guess` (its kind, by
/// which sense, whether nearby) among `candidates`, the guess's kind among them; the rest are
/// its others.
fn reading(
    knowledge: &Knowledge,
    guess: Option<(usize, SenseKind, bool)>,
    candidates: Vec<usize>,
    (features, substance): (Vec<KnownFeature>, Vec<Feature>),
) -> Reading {
    let guessed = guess.map(|(kind, _, _)| kind);
    Reading {
        broader: knowledge
            .broader_of_all(&candidates)
            .and_then(|kind| knowledge.known(kind)),
        guess: guess.and_then(|(kind, by, nearby)| {
            Some(Guess {
                kind: knowledge.known(kind)?,
                by,
                nearby,
            })
        }),
        others: candidates
            .into_iter()
            .filter(|&kind| Some(kind) != guessed)
            .filter_map(|kind| knowledge.known(kind))
            .collect(),
        features,
        substance,
    }
}

/// `features` less any not placed on a scale: what a substance holds, colour aside.
fn banded_only(features: &[Feature]) -> Vec<Feature> {
    features
        .iter()
        .copied()
        .filter(|&feature| banded(feature).is_some())
        .collect()
}
