use std::{collections::BTreeSet, sync::Arc};

use form::Feature;
use quantities::spatial::WorldPosition;
use view::BeliefId;

use crate::surfaces::{Step, position};

/// The stretches guessed from felt patches (spec 0130, 3b.3b settled point 8), each its belief
/// and its samples. A sample is in one stretch at most: the last patch felt near it guesses.
#[derive(Default)]
pub(crate) struct Stretches {
    held: Vec<Held>,
}

struct Held {
    belief: BeliefId,
    steps: BTreeSet<Step>,
    /// The look it shares with its patch, the kind it is guessed as, and what was felt at the
    /// patch, to read it again when a kind is learned.
    look: Vec<Feature>,
    kind: usize,
    felt: Vec<Feature>,
}

impl Stretches {
    /// Holds `steps` as `belief`'s stretch, of `look`, guessed as `kind` from what was `felt`,
    /// taking them from
    /// any earlier stretch. Returns each earlier stretch that lost samples, with the samples
    /// it has left; one left with none is no longer held.
    ///
    /// Cost: O(h · s log s) over h stretches held of s samples, once per new patch.
    pub(crate) fn take(
        &mut self,
        belief: BeliefId,
        steps: BTreeSet<Step>,
        (look, kind, felt): (&[Feature], usize, &[Feature]),
    ) -> Vec<(BeliefId, Arc<[WorldPosition]>)> {
        let mut changed = Vec::new();
        for held in &mut self.held {
            let before = held.steps.len();
            held.steps.retain(|step| !steps.contains(step));
            if held.steps.len() != before {
                changed.push((held.belief, positions(&held.steps)));
            }
        }
        // A stretch left with nothing is dropped (Decision 0130-8); its caller drops its belief.
        self.held.retain(|held| !held.steps.is_empty());
        let (look, felt) = (look.to_vec(), felt.to_vec());
        self.held.push(Held {
            belief,
            steps,
            look,
            kind,
            felt,
        });
        changed
    }

    /// Each stretch's belief, its look, the kind it is guessed as and what was felt.
    pub(crate) fn each(&self) -> impl Iterator<Item = (BeliefId, &[Feature], usize, &[Feature])> {
        self.held.iter().map(|held| {
            let (look, felt) = (held.look.as_slice(), held.felt.as_slice());
            (held.belief, look, held.kind, felt)
        })
    }
}

/// Where `steps` are, in their order.
pub(crate) fn positions(steps: &BTreeSet<Step>) -> Arc<[WorldPosition]> {
    steps.iter().filter_map(|&step| position(step)).collect()
}
