//! A contact: a new patch, judged against what its look leads the character to expect, what a
//! surprise teaches (Decision 0130-5 points 6 and 7), and what its look is then found to be
//! (Decisions 0130-9 to 0130-11). Every sense is the one the contact came by.

use form::Feature;
use observation::{ContactPart, Noticed, Observation, PerceivedPosition};
use quantities::{spatial::WorldPosition, time::SimTime};
use view::{BeliefContent, BeliefLocation};

use super::{HeldPatch, Perception};
use crate::{
    BeliefRecord,
    made_out::MadeOut,
    patches::{Contact, PATCH},
    readings,
    surfaces::Surfaces,
};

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
        let contact = Contact {
            sense: observation.sense,
            part: *part,
            at: *at,
        };
        let Some(unlike_nearest) = self.patches.judge(contact, features) else {
            return;
        };
        let made = MadeOut {
            by: observation.sense,
            features,
        };
        let look = self.look_at(*at);
        let surprised = look.as_deref().and_then(|look| self.surprise(look, made));
        let stood_out = match look.as_deref().and_then(|look| self.looks.get(look)) {
            Some(held) if held.taken_as(made.by).is_some() => surprised.is_some(),
            _ => unlike_nearest,
        };
        if let (Some(look), Some(expected)) = (look.as_deref(), surprised) {
            self.learn(look, made, expected, observation.when);
        }
        let taken = self.form_patch(
            (*part, *at, made),
            look.as_deref(),
            (stood_out, observation.when),
        );
        if let (Some(look), Some(kind)) = (look.as_deref(), taken) {
            self.find_look_as(look, (kind, made), observation.when);
        }
    }

    /// The look a contact at `at` meets: what was made out at the believed solid sample
    /// nearest it, within one spacing; `None` where nothing is believed or made out there.
    fn look_at(&self, at: WorldPosition) -> Option<Vec<Feature>> {
        let surfaces = Surfaces::around(at, |region| self.volume(region));
        let (_, features) = surfaces.solid_nearest(at)?;
        (!features.is_empty()).then(|| features.to_vec())
    }

    /// The kind `look` led the character to expect, as it is taken to be now, if what `made`
    /// made out contradicts it: a surprise (Decision 0169-4).
    fn surprise(&self, look: &[Feature], made: MadeOut<'_>) -> Option<usize> {
        let expected = self.looks.get(look)?.taken_as(made.by)?;
        let fit = self.knowledge.fit(expected, made.by, made.features);
        fit.contradicts().then_some(expected)
    }

    /// Learns from a surprise on `look`, made out as `made` where `expected` was expected,
    /// unless nothing `made` made out contradicts a kind it already may be; the look's reading
    /// then changes.
    fn learn(&mut self, look: &[Feature], made: MadeOut<'_>, expected: usize, when: SimTime) {
        let Some(held) = self.looks.get_mut(look) else {
            return;
        };
        let fits = |kind: usize| {
            !self
                .knowledge
                .fit(kind, made.by, made.features)
                .contradicts()
        };
        if held.candidates().any(fits) {
            return;
        }
        let learned = self.knowledge.learn(held.made_out(), made, expected);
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
        for patch in &self.held_patches {
            let look = patch.look.as_deref().and_then(|look| looks.get(look));
            let (reading, _) = readings::of_patch(knowledge, look, patch.made_out());
            readings.push((patch.belief, reading));
        }
        for (belief, reading) in readings {
            if let Some(record) = self.records.get_mut(&belief) {
                record.reread(reading, when);
            }
        }
    }

    /// Forms a patch's belief, and holds the patch: `part` made out `made` at `at`. The kind
    /// it is taken to be, if any.
    fn form_patch(
        &mut self,
        (part, at, made): (ContactPart, WorldPosition, MadeOut<'_>),
        look: Option<&[Feature]>,
        (stood_out, when): (bool, SimTime),
    ) -> Option<usize> {
        let held = look.and_then(|look| self.looks.get(look));
        let (reading, taken) = readings::of_patch(&self.knowledge, held, made);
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
        let contact = Contact {
            sense: made.by,
            part,
            at,
        };
        self.patches.hold(contact, made.features.to_vec());
        self.held_patches.push(HeldPatch {
            belief: id,
            look: look.map(<[Feature]>::to_vec),
            by: made.by,
            features: made.features.to_vec(),
        });
        taken
    }

    /// Holds that `look` was found to be `kind` by the sense of `made`, everywhere it is seen,
    /// unless that sense already found it under conditions as good (Decisions 0130-9 to
    /// 0130-11, 0169-2), and if so reads it again; a reading that comes out the same isn't sent
    /// again, since the session compares by value.
    ///
    /// Cost: one reading rebuilt, a few small allocations, once per new patch that betters a
    /// finding.
    fn find_look_as(
        &mut self,
        look: &[Feature],
        (kind, made): (usize, MadeOut<'_>),
        when: SimTime,
    ) {
        let Some(held) = self.looks.get_mut(look) else {
            return;
        };
        if !held.find(kind, made) {
            return;
        }
        let reading = readings::of_look(&self.knowledge, held);
        if let Some(record) = self.records.get_mut(&held.belief) {
            record.reread(reading, when);
        }
    }
}
