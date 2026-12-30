use std::{mem::swap, sync::Arc};

use api::Update;
use form::PlaceForm;
use view::{Belief, BeliefContent, BeliefId};

use super::match_by_id::{Matched, match_by_id};

/// What the frontend has been shown of each belief, so each update can say Add, Change or
/// Remove (Decision 0095-3), and say nothing of a belief that hasn't changed (Decision 0108-2).
///
/// Two buffers swapped each call, so once they have grown nothing is allocated but the
/// updates themselves.
#[derive(Default)]
pub(crate) struct Shown {
    /// Each belief as the frontend was last shown it, sorted by id.
    sent: Vec<(BeliefId, Belief)>,
    /// Scratch: during `instruct`, the beliefs shown before it, sorted by id. Between calls,
    /// empty.
    previous: Vec<(BeliefId, Belief)>,
}

impl Shown {
    /// The instructions that bring the frontend to `beliefs`: Add for a belief it hasn't been
    /// shown, Change for one it was shown differently, nothing for one it was shown as it is,
    /// and Remove for one it was shown that `beliefs` no longer holds, all in `BeliefId` order.
    ///
    /// `beliefs` must come in `BeliefId` order, as `Interpolator::between` gives them
    /// (`match_by_id`).
    ///
    /// Cost: O(n + m) in n beliefs and m shown before, each visited once. Each belief sent is
    /// kept as a clone: a place's volume by its `Arc`. With nothing changed, nothing allocates.
    // THROWAWAY until Step E: a changed region is resent whole; send only what changed within
    // it, per chunk (#78).
    pub(crate) fn instruct(&mut self, beliefs: impl Iterator<Item = Belief>) -> Vec<Update> {
        swap(&mut self.sent, &mut self.previous);
        self.sent.clear();
        let now = beliefs.map(|belief| (belief.id, belief));
        let mut updates = Vec::new();
        for matched in match_by_id(self.previous.drain(..), now) {
            match matched {
                Matched::Gone(id, _) => updates.push(Update::Remove(id)),
                Matched::Retained(id, before, belief) => {
                    if !unchanged(&before, &belief) {
                        updates.push(Update::Change(belief.clone()));
                    }
                    self.sent.push((id, belief));
                }
                Matched::New(id, belief) => {
                    updates.push(Update::Add(belief.clone()));
                    self.sent.push((id, belief));
                }
            }
        }
        updates
    }
}

/// Whether the frontend already shows `now`, having been shown `before`. Presences, patches
/// and looks compare by value; a place's volume by identity, never by its samples (about 5,800
/// a region); a stretch by its samples' identity and its reading's value, since perception
/// makes new samples whenever a stretch changes.
fn unchanged(before: &Belief, now: &Belief) -> bool {
    match (&before.content, &now.content) {
        (BeliefContent::Presence { location: was }, BeliefContent::Presence { location: is }) => {
            was == is
        }
        (
            BeliefContent::Place(PlaceForm::Region(was)),
            BeliefContent::Place(PlaceForm::Region(is)),
        ) => Arc::ptr_eq(was, is),
        (was @ BeliefContent::Patch { .. }, is @ BeliefContent::Patch { .. })
        | (was @ BeliefContent::Look { .. }, is @ BeliefContent::Look { .. }) => was == is,
        (
            BeliefContent::Stretch {
                samples: was_at,
                reading: was,
            },
            BeliefContent::Stretch {
                samples: is_at,
                reading: is,
            },
        ) => Arc::ptr_eq(was_at, is_at) && was == is,
        _ => false,
    }
}

#[cfg(test)]
#[path = "shown.tests.rs"]
mod tests;
