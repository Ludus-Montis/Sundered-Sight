//! A contact: a new patch, judged against what its look leads the character to expect, what a
//! surprise teaches (Decision 0130-5 points 6 and 7), and what its look is then taken to be
//! (Decision 0130-9).

use form::{Feature, SenseKind};
use observation::{ContactPart, Noticed, Observation, PerceivedPosition};
use quantities::{spatial::WorldPosition, time::SimTime};
use view::{BeliefContent, BeliefLocation};

use super::{Felt, Perception};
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
        let surprised = look
            .as_deref()
            .and_then(|look| self.surprise(look, features));
        let stood_out = match look.as_deref().and_then(|look| self.looks.get(look)) {
            Some(held) if held.taken_as().is_some() => surprised.is_some(),
            _ => unlike_nearest,
        };
        if let (Some(look), Some(expected)) = (look.as_deref(), surprised) {
            self.learn(look, features, expected, observation.when);
        }
        let held = (*part, *at, features.as_slice());
        let taken = self.form_patch(held, look.as_deref(), (stood_out, observation.when));
        if let (Some(look), Some(kind)) = (look.as_deref(), taken) {
            self.take_look_as(look, (kind, features), observation.when);
        }
    }

    /// The look a contact at `at` meets: what was made out at the believed solid sample
    /// nearest it, within one spacing; `None` where nothing is believed or made out there.
    fn look_at(&self, at: WorldPosition) -> Option<Vec<Feature>> {
        let surfaces = Surfaces::around(at, |region| self.volume(region));
        let (_, features) = surfaces.solid_nearest(at)?;
        (!features.is_empty()).then(|| features.to_vec())
    }

    /// The kind `look` led the character to expect, as it is taken to be now, if `felt`
    /// doesn't fit it: a surprise.
    fn surprise(&self, look: &[Feature], felt: &[Feature]) -> Option<usize> {
        let expected = self.looks.get(look)?.taken_as()?;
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
        if held.candidates().any(fits) {
            return;
        }
        let learned = self.knowledge.learn(look, felt, expected);
        held.others.push(learned);
        self.reread(when);
    }

    /// Reads every look and patch again from what it rests on, after a kind is learned (spec
    /// 0130, 3b.3b settled point 10). Whether a patch stood out stays as it was; a reading that
    /// comes out the same isn't sent again, since the session compares by value.
    ///
    /// Cost: O(l + p) readings rebuilt over l looks and p patches, each a few small
    /// allocations; once per kind learned, which is rare.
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

    /// Takes `look` to be `kind`, as felt `felt` on a patch of it, everywhere it is seen
    /// (Decision 0130-9), and reads it again; a reading that comes out the same isn't sent
    /// again, since the session compares by value.
    ///
    /// Cost: one reading rebuilt, a few small allocations, once per new patch.
    fn take_look_as(&mut self, look: &[Feature], (kind, felt): (usize, &[Feature]), when: SimTime) {
        let Some(held) = self.looks.get_mut(look) else {
            return;
        };
        held.felt = Some((kind, felt.to_vec()));
        let reading = readings::of_look(&self.knowledge, held);
        if let Some(record) = self.records.get_mut(&held.belief) {
            record.reread(reading, when);
        }
    }
}
