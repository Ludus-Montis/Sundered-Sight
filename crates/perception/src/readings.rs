//! The readings perception sends (Decision 0130-5 point 9; spec 0130, 3b.3b settled point 9):
//! of a look and of a patch, each with what the sense that first made it out takes it to be,
//! and what a later sense found it to be (Decisions 0130-10, 0130-11). Each sense is the one
//! its observation came by.

use std::collections::BTreeMap;

use form::SenseKind;
use view::{Guess, KnownFeature, Reading};

use crate::{Knowledge, fold::fold, looks::Look, made_out::MadeOut};

/// A look's reading: its sense's guess, what a later sense last found it to be anywhere on it,
/// and its features as its sense made them out.
pub(crate) fn of_look(knowledge: &Knowledge, look: &Look) -> Reading {
    reading(
        knowledge,
        look,
        &look.found_kinds(),
        fold(&[look.made_out()]),
    )
}

/// A patch's reading, made out as `made` on `look`, and the kind it is taken to be: the first
/// of the look's candidates whose ranges for `made`'s sense fit what it made out. Its guess is
/// its look's. With no look, guessed by `made`'s sense alone.
pub(crate) fn of_patch(
    knowledge: &Knowledge,
    look: Option<&Look>,
    made: MadeOut<'_>,
) -> (Reading, Option<usize>) {
    let Some(look) = look else {
        return of_patch_without_look(knowledge, made);
    };
    let taken = look.candidates().find(|&kind| {
        knowledge
            .kind(kind)
            .is_some_and(|kind| kind.fits(made.by, made.features))
    });
    let found = taken.map(|kind| (made.by, kind)).into_iter().collect();
    let reading = reading(knowledge, look, &found, fold(&[look.made_out(), made]));
    (reading, taken)
}

/// A patch made out as `made` with no look to read it against, whichever sense made it out,
/// and the kind it is taken to be: guessed by `made`'s sense as a look is by its own (Decision
/// 0130-11).
fn of_patch_without_look(knowledge: &Knowledge, made: MadeOut<'_>) -> (Reading, Option<usize>) {
    let (guess, others) = knowledge.guessed(made.by, made.features);
    // Its candidates without a new list: the guess alone, or with none, its others.
    let candidates = match &guess {
        Some(only) => std::slice::from_ref(only),
        None => others.as_slice(),
    };
    let reading = Reading {
        broader: knowledge
            .broader_of_all(candidates)
            .and_then(|kind| knowledge.known(kind)),
        guess: sensed(knowledge, guess, made.by),
        found: BTreeMap::new(),
        others: others
            .into_iter()
            .filter_map(|kind| knowledge.known(kind))
            .collect(),
        features: fold(&[made]),
    };
    (reading, guess)
}

/// A reading of what was made out, `features`, on `look`: guessed as the look's sense guessed
/// it, `found` by each later sense, and its others the look's candidates that are neither.
fn reading(
    knowledge: &Knowledge,
    look: &Look,
    found: &BTreeMap<SenseKind, usize>,
    features: Vec<KnownFeature>,
) -> Reading {
    let candidates = look.candidates().collect::<Vec<_>>();
    let is_found = |kind: usize| found.values().any(|&held| held == kind);
    Reading {
        broader: knowledge
            .broader_of_all(&candidates)
            .and_then(|kind| knowledge.known(kind)),
        guess: sensed(knowledge, look.guess, look.by),
        found: found
            .iter()
            .filter_map(|(&sense, &kind)| Some((sense, knowledge.known(kind)?)))
            .collect(),
        others: candidates
            .into_iter()
            .filter(|&kind| Some(kind) != look.guess && !is_found(kind))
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
