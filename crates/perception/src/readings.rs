//! The readings perception sends (Decision 0130-5 point 9; spec 0130, 3b.3b settled point 9):
//! of a look and of a patch, each with what sight takes it to be and what touch found it to be
//! (Decision 0130-10).

use form::{Feature, SenseKind};
use view::{KnownFeature, Reading};

use crate::{Knowledge, fold::fold, looks::Look};

/// A look's reading: sight's guess, what it was last felt as, and its features as sight made
/// them out.
pub(crate) fn of_look(knowledge: &Knowledge, look: &Look) -> Reading {
    reading(knowledge, look, look.felt, fold(&look.features, &[]))
}

/// A patch's reading, felt as `felt` on `look`, and the kind it is taken to be: the first of
/// the look's candidates whose ranges for touch fit what was felt. Its guess is its look's, by
/// sight. With no look, only what was felt.
pub(crate) fn of_patch(
    knowledge: &Knowledge,
    look: Option<&Look>,
    felt: &[Feature],
) -> (Reading, Option<usize>) {
    let Some(look) = look else {
        let reading = Reading {
            broader: None,
            guess: None,
            felt: None,
            others: Vec::new(),
            features: fold(&[], felt),
        };
        return (reading, None);
    };
    let taken = look.candidates().find(|&kind| {
        knowledge
            .kind(kind)
            .is_some_and(|kind| kind.fits(SenseKind::Touch, felt))
    });
    let reading = reading(knowledge, look, taken, fold(&look.features, felt));
    (reading, taken)
}

/// A reading of what was made out, `features`, on `look`: guessed as sight guessed the look,
/// felt as `felt`, and its others the look's candidates that are neither.
fn reading(
    knowledge: &Knowledge,
    look: &Look,
    felt: Option<usize>,
    features: Vec<KnownFeature>,
) -> Reading {
    let candidates = look.candidates().collect::<Vec<_>>();
    let known = |kind: Option<usize>| kind.and_then(|kind| knowledge.known(kind));
    Reading {
        broader: known(knowledge.broader_of_all(&candidates)),
        guess: known(look.guess),
        felt: known(felt),
        others: candidates
            .into_iter()
            .filter(|&kind| Some(kind) != look.guess && Some(kind) != felt)
            .filter_map(|kind| knowledge.known(kind))
            .collect(),
        features,
    }
}
