use std::sync::Arc;

use form::{PlaceForm, SampledVolume};
use observation::{Noticed, Observation, PerceivedPosition};
use quantities::{spatial::WorldPosition, time::SimTime};
use view::{Belief, BeliefContent, BeliefId, BeliefLocation, Reading};

/// Perception's own record of one belief: what it holds, and what it is based on. Private to
/// perception: only the `Belief` it makes reaches a frontend.
pub(crate) struct BeliefRecord {
    /// What is believed: a presence and where it is, or a place and its form.
    content: BeliefContent,
    /// When that was last observed, so an older report can't overwrite a newer one.
    when: SimTime,
}

impl BeliefRecord {
    /// A record of `content`, last observed `when`.
    pub(crate) fn new(content: BeliefContent, when: SimTime) -> Self {
        Self { content, when }
    }

    /// A record from a first observation of a presence or a place; `None` for a contact.
    pub(crate) fn from_observation(observation: &Observation) -> Option<Self> {
        Some(Self::new(
            Self::content_of(&observation.noticed)?,
            observation.when,
        ))
    }

    /// Revises it with `observation`, unless the record already rests on a later one. A place's
    /// new form replaces the old one, whose shared volume is never changed.
    pub(crate) fn revise(&mut self, observation: &Observation) {
        if observation.when < self.when {
            return;
        }
        if let Some(revised) = Self::from_observation(observation) {
            *self = revised;
        }
    }

    /// The volume it holds, if it is of a region.
    pub(crate) fn volume(&self) -> Option<&SampledVolume> {
        match &self.content {
            BeliefContent::Place(PlaceForm::Region(volume)) => Some(volume),
            _ => None,
        }
    }

    /// A stretch's belief with `samples` in place of its own, as of `when`; any other
    /// belief is left as it is.
    pub(crate) fn resample(&mut self, samples: Arc<[WorldPosition]>, when: SimTime) {
        if let BeliefContent::Stretch { samples: held, .. } = &mut self.content {
            *held = samples;
            self.when = when;
        }
    }

    /// A patch's, look's or stretch's belief with `reading` in place of its own, as of
    /// `when`; any other belief is left as it is.
    pub(crate) fn reread(&mut self, reading: Reading, when: SimTime) {
        if let BeliefContent::Patch { reading: held, .. }
        | BeliefContent::Look { reading: held, .. }
        | BeliefContent::Stretch { reading: held, .. } = &mut self.content
        {
            *held = reading;
            self.when = when;
        }
    }

    /// The belief as a frontend sees it.
    pub(crate) fn as_belief(&self, id: BeliefId) -> Belief {
        Belief {
            id,
            content: self.content.clone(),
        }
    }

    /// What a sense noticed of a presence or a place, as a belief's content: in 3a, exactly
    /// what the sense reported. `None` for a contact.
    fn content_of(noticed: &Noticed) -> Option<BeliefContent> {
        match noticed {
            Noticed::Presence { position, .. } => Some(BeliefContent::Presence {
                location: Self::location_of(*position),
            }),
            Noticed::Place(form) => Some(BeliefContent::Place(form.clone())),
            Noticed::Contact { .. } => None,
        }
    }

    /// Where a sense placed something, as a belief: in 3a, exactly what the sense reported.
    /// Later, perception's own rules apply here: precision growing as a belief ages, several
    /// observations narrowing it, and areas no single observation reports (#92).
    fn location_of(position: PerceivedPosition) -> BeliefLocation {
        let PerceivedPosition::At { at, precision } = position;
        BeliefLocation::At { at, precision }
    }
}
