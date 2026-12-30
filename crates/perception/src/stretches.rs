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
    /// The look it shares with its patch, and the kind it is guessed as, to read it again
    /// when a kind is learned.
    look: Vec<Feature>,
    kind: usize,
}

impl Stretches {
    /// Holds `steps` as `belief`'s stretch, of `look` and guessed as `kind`, taking them from
    /// any earlier stretch. Returns each earlier stretch that lost samples, with the samples
    /// it has left.
    ///
    /// Cost: O(h · s log s) over h stretches held of s samples, once per new patch.
    pub(crate) fn take(
        &mut self,
        belief: BeliefId,
        steps: BTreeSet<Step>,
        (look, kind): (&[Feature], usize),
    ) -> Vec<(BeliefId, Arc<[WorldPosition]>)> {
        let mut changed = Vec::new();
        for held in &mut self.held {
            let before = held.steps.len();
            held.steps.retain(|step| !steps.contains(step));
            if held.steps.len() != before {
                changed.push((held.belief, positions(&held.steps)));
            }
        }
        let look = look.to_vec();
        self.held.push(Held {
            belief,
            steps,
            look,
            kind,
        });
        changed
    }

    /// Each stretch's belief, its look and the kind it is guessed as.
    pub(crate) fn each(&self) -> impl Iterator<Item = (BeliefId, &[Feature], usize)> {
        self.held
            .iter()
            .map(|held| (held.belief, held.look.as_slice(), held.kind))
    }
}

/// Where `steps` are, in their order.
pub(crate) fn positions(steps: &BTreeSet<Step>) -> Arc<[WorldPosition]> {
    steps.iter().filter_map(|&step| position(step)).collect()
}
