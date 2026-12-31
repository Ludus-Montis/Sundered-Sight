//! A contact: a new patch, judged against what its look leads the character to expect, and
//! what a surprise teaches (Decision 0130-5 points 6 and 7).

use form::{Feature, SenseKind};
use observation::{ContactPart, Noticed, Observation, PerceivedPosition};
use quantities::{spatial::WorldPosition, time::SimTime};
use view::{BeliefContent, BeliefLocation};

use super::{Felt, Perception};
use crate::{BeliefRecord, contiguity, patches::PATCH, readings, stretches, surfaces::Surfaces};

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
        let surprised = look
            .as_deref()
            .and_then(|look| self.surprise(look, features));
        let stood_out = match look.as_deref().and_then(|look| self.looks.get(look)) {
            Some(held) if held.guess.is_some() => surprised.is_some(),
            _ => unlike_nearest,
        };
        if let (Some(look), Some(expected)) = (look.as_deref(), surprised) {
            self.learn(look, features, expected, observation.when);
        }
        let held = (*part, *at, features.as_slice());
        let taken = self.form_patch(held, look.as_deref(), (stood_out, observation.when));
        if let (Some(look), Some(kind)) = (look.as_deref(), taken) {
            self.guess_nearby(*at, (look, kind, features), observation.when);
        }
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
        self.reread(when);
    }

    /// Reads every look, patch and stretch again from what it rests on, after a kind is
    /// learned (spec 0130, 3b.3b settled point 10). Whether a patch stood out stays as it was;
    /// a reading that comes out the same isn't sent again, since the session compares by
    /// value.
    ///
    /// Cost: O(l + p + s) readings rebuilt over l looks, p patches and s stretches, each a
    /// few small allocations; once per kind learned, which is rare.
    fn reread(&mut self, when: SimTime) {
        let knowledge = &self.knowledge;
        let looks = &self.looks;
        let mut readings = Vec::new();
        for look in looks.each() {
            readings.push((look.belief, readings::of_look(knowledge, look)));
        }
        for patch in &self.felt {
            let look = patch.look.as_deref().and_then(|look| looks.get(look));
            let (reading, _) = readings::of_patch(knowledge, look, &patch.features);
            readings.push((patch.belief, reading));
        }
        for (belief, look, kind, felt) in self.stretches.each() {
            if let Some(look) = looks.get(look) {
                readings.push((belief, readings::of_stretch(knowledge, look, (kind, felt))));
            }
        }
        for (belief, reading) in readings {
            if let Some(record) = self.records.get_mut(&belief) {
                record.reread(reading, when);
            }
        }
    }

    /// Forms a patch's belief, and holds the patch: `part` felt `felt` at `at`. The kind it
    /// is taken to be, if any.
    fn form_patch(
        &mut self,
        (part, at, felt): (ContactPart, WorldPosition, &[Feature]),
        look: Option<&[Feature]>,
        (stood_out, when): (bool, SimTime),
    ) -> Option<usize> {
        let held = look.and_then(|look| self.looks.get(look));
        let (reading, taken) = readings::of_patch(&self.knowledge, held, felt);
        let location = BeliefLocation::At {
            at,
            precision: PATCH,
        };
        let content = BeliefContent::Patch {
            location,
            reading,
            stood_out,
        };
        let id = self.next_id();
        self.records.insert(id, BeliefRecord::new(content, when));
        self.patches.hold(part, at, felt.to_vec());
        self.felt.push(Felt {
            belief: id,
            look: look.map(<[Feature]>::to_vec),
            features: felt.to_vec(),
        });
        taken
    }

    /// Forms the stretch of `look` joined to a patch felt at `at` as `kind` (spec 0130, 3b.3b
    /// settled points 2 and 8; Decision 0130-8), taking its samples from earlier stretches,
    /// which change, or are dropped when left with none.
    fn guess_nearby(
        &mut self,
        at: WorldPosition,
        (look, kind, felt): (&[Feature], usize, &[Feature]),
        when: SimTime,
    ) {
        let Some(held) = self.looks.get(look) else {
            return;
        };
        let reading = readings::of_stretch(&self.knowledge, held, (kind, felt));
        let surfaces = Surfaces::around(at, |region| self.volume(region));
        let Some((start, _)) = surfaces.solid_nearest(at) else {
            return;
        };
        let steps = contiguity::trace(&surfaces, start, look);
        let samples = stretches::positions(&steps);
        let id = self.next_id();
        for (earlier, left) in self.stretches.take(id, steps, (look, kind, felt)) {
            if left.is_empty() {
                self.records.remove(&earlier);
            } else if let Some(record) = self.records.get_mut(&earlier) {
                record.resample(left, when);
            }
        }
        let content = BeliefContent::Stretch { samples, reading };
        self.records.insert(id, BeliefRecord::new(content, when));
    }
}
