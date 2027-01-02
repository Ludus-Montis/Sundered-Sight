use std::collections::BTreeMap;

use form::{Feature, PlaceForm, Pose, RegionIndex, SampledVolume, SenseKind};
use observation::{Noticed, Observation};
use quantities::time::SimTime;
use view::{Belief, BeliefContent, BeliefId};

use super::{
    BeliefRecord, Evidence, Knowledge, Patches,
    looks::{Look, Looks},
    made_out::MadeOut,
    readings,
};

mod contact;

/// A patch, as perception reads it again: its belief, the look it met, the sense that made it
/// out, and what that sense made out.
struct HeldPatch {
    belief: BeliefId,
    look: Option<Vec<Feature>>,
    by: SenseKind,
    features: Vec<Feature>,
}

impl HeldPatch {
    /// What its sense made out.
    fn made_out(&self) -> MadeOut<'_> {
        MadeOut {
            by: self.by,
            features: &self.features,
        }
    }
}

/// One character's knowledge and beliefs about what is around it, formed and revised only
/// from observations, never from the truth (Decisions 0020-1, 0021-1, 0130-5).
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
    /// The kinds the character knows.
    knowledge: Knowledge,
    /// The looks it has seen and what each may be; their beliefs are among `records`.
    looks: Looks,
    /// Each patch's belief, the look it met and what was made out, to read it again when a
    /// kind is learned (spec 0130, 3b.3b settled point 10).
    held_patches: Vec<HeldPatch>,
    /// The character's own body's latest pose, felt by its body sense, its belief, and when it
    /// was felt (Decision 0184-14): beside the belief, never in it, so a frontend is sent it as
    /// an update of its own.
    own_pose: Option<(BeliefId, Pose, SimTime)>,
    /// The number the next belief formed will get.
    next: u64,
}

impl Perception {
    /// A character who knows no kind and believes in nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// A character who knows `knowledge`'s kinds and believes in nothing yet.
    pub fn knowing(knowledge: Knowledge) -> Self {
        Self {
            knowledge,
            ..Self::default()
        }
    }

    /// Believes what one observation says, the one way perception learns anything (Decision
    /// 0021-1): it forms a belief about a presence or place not yet believed in, or revises the
    /// belief it has, unless that belief comes from a later observation; a place's looks not
    /// yet seen are matched against what the character knows; a contact that is new becomes a
    /// patch, and may surprise.
    ///
    /// Cost: O(log n) in n beliefs, for two map lookups; a place also matches each look new
    /// to it, and a contact costs as [`Patches::judge`] says, and a reading of its look.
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
        match &observation.noticed {
            Noticed::Place(PlaceForm::Region(volume)) => {
                for features in volume.palette().entries() {
                    let made = MadeOut {
                        by: observation.sense,
                        features,
                    };
                    self.match_look(made, observation.when);
                }
            }
            Noticed::Presence { features, .. } => {
                let made = MadeOut {
                    by: observation.sense,
                    features,
                };
                self.match_look(made, observation.when);
            }
            Noticed::Body { pose, .. } => self.feel_pose(pose, observation.when),
            Noticed::Contact { .. } => {}
        }
    }

    /// The character's own body's latest pose, and the belief it belongs to, if it has felt
    /// its body.
    pub fn own_pose(&self) -> Option<(BeliefId, &Pose)> {
        self.own_pose.as_ref().map(|(id, pose, _)| (*id, pose))
    }

    /// Holds `pose`, felt `when`, as the own body's, unless a later one is held.
    ///
    /// Cost: a copy of the pose, one small allocation, when it is newer.
    fn feel_pose(&mut self, pose: &Pose, when: SimTime) {
        // The body's belief is formed from the same observation before its pose is felt
        // (`believe`), so it is always there; with none, there is no body to pose.
        let Some(&id) = self.beliefs_by_evidence.get(&Evidence::OwnBody) else {
            return;
        };
        if self
            .own_pose
            .as_ref()
            .is_some_and(|(_, _, held)| *held > when)
        {
            return;
        }
        self.own_pose = Some((id, pose.clone(), when));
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

    /// Forms a `Look` belief for what `made` made out, unless it is nothing or a look already
    /// held, matched against what the character knows: the one matcher for whatever a sense
    /// makes out, a place's palette entry or a presence (Decision 0169-3), and later an
    /// occurrence.
    ///
    /// Cost: O(l) over l looks held, a handful, to find it held. A new look is matched once:
    /// what [`Knowledge::guessed`](crate::Knowledge) costs for its f features, then its
    /// features cloned twice, into the look and its belief, and its reading built.
    fn match_look(&mut self, made: MadeOut<'_>, when: SimTime) {
        if made.features.is_empty() || self.looks.get(made.features).is_some() {
            return;
        }
        let id = self.next_id();
        let look = Look::matched(made, id, &self.knowledge);
        let content = BeliefContent::Look {
            features: look.features.clone(),
            reading: readings::of_look(&self.knowledge, &look),
        };
        self.records.insert(id, BeliefRecord::new(content, when));
        self.looks.hold(look);
    }

    /// The believed volume of `region`, if it is seen.
    fn volume(&self, region: RegionIndex) -> Option<&SampledVolume> {
        let id = self.beliefs_by_evidence.get(&Evidence::Region(region))?;
        self.records.get(id)?.volume()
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
