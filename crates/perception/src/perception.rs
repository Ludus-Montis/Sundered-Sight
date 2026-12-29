use std::collections::BTreeMap;

use observation::Observation;
use view::{Belief, BeliefId};

use super::{BeliefRecord, Evidence};

/// One character's beliefs about what is around it, formed and revised only from
/// observations, never from the truth (Decisions 0020-1, 0021-1).
#[derive(Default)]
pub struct Perception {
    /// Which belief each piece of evidence is of (Decision 0086-2): a sense's presence, or a
    /// place. Binding senses later is pointing a second key at an existing belief.
    beliefs_by_evidence: BTreeMap<Evidence, BeliefId>,
    /// Perception's record of each belief, in the order the beliefs were formed.
    records: BTreeMap<BeliefId, BeliefRecord>,
    /// The number the next belief formed will get.
    next: u64,
}

impl Perception {
    /// A character who believes in nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Believes what one observation says, the one way perception learns anything (Decision
    /// 0021-1):
    /// it forms a belief about a presence or place not yet believed in, or revises the belief
    /// it has, unless that belief comes from a later observation.
    ///
    /// Cost: O(log n) in n beliefs, for two map lookups.
    pub fn believe(&mut self, observation: &Observation) {
        // Contacts become felt patches in 3b.2's next step (Decision 0130-3).
        let Some(evidence) = Evidence::of(observation) else {
            return;
        };
        match self.beliefs_by_evidence.get(&evidence) {
            Some(id) => {
                if let Some(record) = self.records.get_mut(id) {
                    record.revise(observation);
                }
            }
            None => self.form(evidence, observation),
        }
    }

    /// Every belief the character holds, in `BeliefId` order, which is the order they were
    /// formed.
    ///
    /// Cost: O(n) in n beliefs, as they are walked. Each is cloned: a place's volume by its
    /// `Arc`, never its samples.
    pub fn beliefs(&self) -> impl Iterator<Item = Belief> + '_ {
        self.records
            .iter()
            .map(|(&id, record)| record.as_belief(id))
    }

    /// Forms a new belief about what `evidence` is of, from its first observation.
    ///
    /// After `u64::MAX` beliefs, later ones share the last number: a known limit, far beyond
    /// any game.
    fn form(&mut self, evidence: Evidence, observation: &Observation) {
        let Some(record) = BeliefRecord::from_observation(observation) else {
            return;
        };
        let id = BeliefId::new(self.next);
        self.next = self.next.saturating_add(1);
        self.beliefs_by_evidence.insert(evidence, id);
        self.records.insert(id, record);
    }
}
