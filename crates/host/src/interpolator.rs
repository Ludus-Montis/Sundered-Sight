use std::collections::BTreeMap;

use view::{Belief, BeliefId};

use super::KeyframePair;

// One belief's location at the previous tick and the latest.
#[derive(Debug, Default)]
pub(super) struct Interpolator {
    pairs: BTreeMap<BeliefId, KeyframePair>,
}

impl Interpolator {
    pub fn record(&mut self, belief: Belief) {
        self.pairs
            .entry(belief.id)
            .and_modify(|pair| pair.shift(belief.location))
            .or_insert(KeyframePair::new(belief.location));
    }
}
