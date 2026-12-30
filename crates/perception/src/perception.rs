use std::collections::BTreeMap;

use observation::{Noticed, Observation, PerceivedPosition};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation, KnownFeature, Reading};

use super::{BeliefRecord, Evidence, Patches, patches::PATCH};

/// One character's beliefs about what is around it, formed and revised only from
/// observations, never from the truth (Decisions 0020-1, 0021-1).
#[derive(Default)]
pub struct Perception {
    /// Which belief each piece of evidence is of (Decision 0086-2): a sense's presence, or a
    /// place. Binding senses later is pointing a second key at an existing belief.
    beliefs_by_evidence: BTreeMap<Evidence, BeliefId>,
    /// Perception's record of each belief, in the order the beliefs were formed.
    records: BTreeMap<BeliefId, BeliefRecord>,
    /// The patches the character has made out, to judge whether a contact is new (Decision
    /// 0130-3); their beliefs are among `records`.
    patches: Patches,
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
    /// it has, unless that belief comes from a later observation; a contact that is new becomes
    /// a patch.
    ///
    /// Cost: O(log n) in n beliefs, for two map lookups; a contact also walks the patches held,
    /// as [`Patches::judge`] says.
    pub fn believe(&mut self, observation: &Observation) {
        let Some(evidence) = Evidence::of(observation) else {
            self.hold_contact(observation);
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
    fn form(&mut self, evidence: Evidence, observation: &Observation) {
        let Some(record) = BeliefRecord::from_observation(observation) else {
            return;
        };
        let id = self.next_id();
        self.beliefs_by_evidence.insert(evidence, id);
        self.records.insert(id, record);
    }

    /// Holds a contact as a new patch, if it is new (Decision 0130-3).
    fn hold_contact(&mut self, observation: &Observation) {
        let Noticed::Contact {
            part,
            position: PerceivedPosition::At { at, .. },
            features,
        } = &observation.noticed
        else {
            return;
        };
        let Some(stood_out) = self.patches.judge(*part, *at, features) else {
            return;
        };
        let location = BeliefLocation::At {
            at: *at,
            precision: PATCH,
        };
        let by = observation.sense;
        let known = features
            .iter()
            .map(|&feature| KnownFeature {
                feature,
                by: vec![by],
            })
            .collect();
        let reading = Reading {
            broader: None,
            guess: None,
            others: Vec::new(),
            features: known,
        };
        let content = BeliefContent::Patch {
            location,
            reading,
            stood_out,
        };
        let id = self.next_id();
        self.records
            .insert(id, BeliefRecord::new(content, observation.when));
        self.patches.hold(*part, *at, features.clone());
    }

    /// The number for a belief being formed.
    ///
    /// After `u64::MAX` beliefs, later ones share the last number: a known limit, far beyond
    /// any game.
    fn next_id(&mut self) -> BeliefId {
        let id = BeliefId::new(self.next);
        self.next = self.next.saturating_add(1);
        id
    }
}
