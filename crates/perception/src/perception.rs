use std::collections::BTreeMap;

use observation::Observation;
use view::BeliefId;

use super::SensedPresence;

pub struct Perception {
    /// Which belief each sense's presence is (Decision 0086-2): binding senses later is
    /// pointing a second key at an existing belief.
    beliefs_by_presence: BTreeMap<SensedPresence, BeliefId>,
    /// What is believed of each, with when it was last observed.
    held: BTreeMap<BeliefId, Held>, // Held { at, precision, when }: private
    next: u64,
}

impl Perception {
    pub fn new() -> Self {
        Self {
            beliefs_by_presence: BTreeMap::new(),
            held: BTreeMap::new(),
            next: 0,
        }
    }

    pub fn observe(&mut self, observation: Observation) {}
}
