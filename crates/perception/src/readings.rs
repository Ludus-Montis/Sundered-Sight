//! The readings perception sends (Decision 0130-5 point 9; spec 0130, 3b.3b settled point 9):
//! of a look and of a patch, each with what the sense that first made it out takes it to be,
//! and what a later sense found it to be (Decisions 0130-10, 0130-11).

use form::{Feature, SenseKind};
use view::{Guess, KnownFeature, Reading};

use crate::{Knowledge, fold::fold, looks::Look};

/// A look's reading: sight's guess, what touch last found it to be anywhere on it, and its
/// features as sight made them out.
pub(crate) fn of_look(knowledge: &Knowledge, look: &Look) -> Reading {
    reading(knowledge, look, look.felt, fold(&look.features, &[]))
}

/// A patch's reading, felt as `felt` on `look`, and the kind it is taken to be: the first of
/// the look's candidates whose ranges for touch fit what was felt. Its guess is its look's, by
/// sight. With no look, guessed by touch alone.
pub(crate) fn of_patch(
    knowledge: &Knowledge,
    look: Option<&Look>,
    felt: &[Feature],
) -> (Reading, Option<usize>) {
    let Some(look) = look else {
        return of_unseen(knowledge, felt);
    };
    let taken = look.candidates().find(|&kind| {
        knowledge
            .kind(kind)
            .is_some_and(|kind| kind.fits(SenseKind::Touch, felt))
    });
    let reading = reading(knowledge, look, taken, fold(&look.features, felt));
    (reading, taken)
}

/// A patch felt as `felt` where nothing was seen, and the kind it is taken to be: guessed by
/// touch as a look is by sight (Decision 0130-11).
fn of_unseen(knowledge: &Knowledge, felt: &[Feature]) -> (Reading, Option<usize>) {
    let (guess, others) = knowledge.guessed(SenseKind::Touch, felt);
    let candidates = guess
        .into_iter()
        .chain(others.iter().copied())
        .collect::<Vec<_>>();
    let reading = Reading {
        broader: knowledge
            .broader_of_all(&candidates)
            .and_then(|kind| knowledge.known(kind)),
        guess: sensed(knowledge, guess, SenseKind::Touch),
        found: None,
        others: others
            .into_iter()
            .filter_map(|kind| knowledge.known(kind))
            .collect(),
        features: fold(&[], felt),
    };
    (reading, guess)
}

/// A reading of what was made out, `features`, on `look`: guessed as sight guessed the look,
/// found by touch as `felt`, and its others the look's candidates that are neither.
fn reading(
    knowledge: &Knowledge,
    look: &Look,
    felt: Option<usize>,
    features: Vec<KnownFeature>,
) -> Reading {
    let candidates = look.candidates().collect::<Vec<_>>();
    Reading {
        broader: knowledge
            .broader_of_all(&candidates)
            .and_then(|kind| knowledge.known(kind)),
        guess: sensed(knowledge, look.guess, SenseKind::Sight),
        found: sensed(knowledge, felt, SenseKind::Touch),
        others: candidates
            .into_iter()
            .filter(|&kind| Some(kind) != look.guess && Some(kind) != felt)
            .filter_map(|kind| knowledge.known(kind))
            .collect(),
        features,
    }
}

/// `kind`, as `by` took it to be.
fn sensed(knowledge: &Knowledge, kind: Option<usize>, by: SenseKind) -> Option<Guess> {
    Some(Guess {
        kind: knowledge.known(kind?)?,
        by,
    })
}
