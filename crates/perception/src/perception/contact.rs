//! A contact: a new patch, judged against what its look leads the character to expect, and
//! what a surprise teaches (Decision 0130-5 points 6 and 7).

use form::{Feature, SenseKind};
use observation::{ContactPart, Noticed, Observation, PerceivedPosition};
use quantities::{spatial::WorldPosition, time::SimTime};
use view::{BeliefContent, BeliefLocation};

use super::Perception;
use crate::{BeliefRecord, patches::PATCH, readings, surfaces::Surfaces};

impl Perception {
    /// Holds a contact as a new patch, if it is new (Decision 0130-3): judged against what its
    /// look leads the character to expect, a surprise teaching a kind.
    pub(super) fn hold_contact(&mut self, observation: &Observation) {
        let Noticed::Contact {
            part,
            position: PerceivedPosition::At { at, .. },
            features,
        } = &observation.noticed
        else {
            return;
        };
        let Some(unlike_nearest) = self.patches.judge(*part, *at, features) else {
            return;
        };
        let look = self.look_at(*at);
        let surprised = look.as_deref().and_then(|look| self.surprise(look, features));
        let stood_out = match look.as_deref().and_then(|look| self.looks.get(look)) {
            Some(held) if held.guess.is_some() => surprised.is_some(),
            _ => unlike_nearest,
        };
        if let (Some(look), Some(expected)) = (look.as_deref(), surprised) {
            self.learn(look, features, expected, observation.when);
        }
        self.form_patch(*part, *at, features, look.as_deref(), (stood_out, observation.when));
    }

    /// The look a contact at `at` meets: what was made out at the believed solid sample
    /// nearest it, within one spacing; `None` where nothing is believed or made out there.
    fn look_at(&self, at: WorldPosition) -> Option<Vec<Feature>> {
        let surfaces = Surfaces::around(at, |region| self.volume(region));
        let (_, features) = surfaces.solid_nearest(at)?;
        (!features.is_empty()).then(|| features.to_vec())
    }

    /// The kind `look` led the character to expect, if `felt` doesn't fit it: a surprise.
    fn surprise(&self, look: &[Feature], felt: &[Feature]) -> Option<usize> {
        let expected = self.looks.get(look)?.guess?;
        let kind = self.knowledge.kind(expected)?;
        (!kind.fits(SenseKind::Touch, felt)).then_some(expected)
    }

    /// Learns from a surprise on `look`, felt as `felt` where `expected` was expected, unless
    /// a kind it already may be fits what was felt; the look's reading then changes.
    fn learn(&mut self, look: &[Feature], felt: &[Feature], expected: usize, when: SimTime) {
        let Some(held) = self.looks.get_mut(look) else {
            return;
        };
        let fits = |kind: usize| {
            self.knowledge
                .kind(kind)
                .is_some_and(|kind| kind.fits(SenseKind::Touch, felt))
        };
        if held.others.iter().any(|&kind| fits(kind)) {
            return;
        }
        let learned = self.knowledge.learn(look, felt, expected);
        held.others.push(learned);
        let content = BeliefContent::Look {
            features: held.features.clone(),
            reading: readings::of_look(&self.knowledge, held),
        };
        if let Some(record) = self.records.get_mut(&held.belief) {
            record.hold(content, when);
        }
    }

    /// Forms a patch's belief, and holds the patch.
    fn form_patch(
        &mut self,
        part: ContactPart,
        at: WorldPosition,
        felt: &[Feature],
        look: Option<&[Feature]>,
        (stood_out, when): (bool, SimTime),
    ) {
        let held = look.and_then(|look| self.looks.get(look));
        let (reading, _) = readings::of_patch(&self.knowledge, held, felt);
        let location = BeliefLocation::At { at, precision: PATCH };
        let content = BeliefContent::Patch {
            location,
            reading,
            stood_out,
        };
        let id = self.next_id();
        self.records.insert(id, BeliefRecord::new(content, when));
        self.patches.hold(part, at, felt.to_vec());
    }
}
