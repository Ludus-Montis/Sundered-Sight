use std::collections::BTreeMap;

use observation::Observation;
use view::BeliefId;

use crate::belief_record::BeliefRecord;

use super::SensedPresence;

/// One character's beliefs about what is around it, formed and revised only from
/// observations, never from the truth (Decisions 0020-1, 0021-1).
pub struct Perception {
    /// Which belief each sense's presence is (Decision 0086-2): binding senses later is
    /// pointing a second key at an existing belief.
    beliefs_by_presence: BTreeMap<SensedPresence, BeliefId>,
    /// What is believed of each, with when it was last observed.
    held: BTreeMap<BeliefId, BeliefRecord>, // Held { at, precision, when }: private
    next: u64,
}

impl Perception {
    /// A character who believes in nothing yet.
    pub fn new() -> Self {
        Self {
            beliefs_by_presence: BTreeMap::new(),
            held: BTreeMap::new(),
            next: 0,
        }
    }

    /// Takes in one observation, the one way perception learns anything (Decision 0021-1):
    /// it forms a belief about a presence not yet believed in, or revises the belief it has,
    /// unless that belief comes from a later observation.
    pub fn observe(&mut self, observation: Observation) {
        let number = observation.noticed.subject;
        let position = observation.noticed.position;
    }
}
