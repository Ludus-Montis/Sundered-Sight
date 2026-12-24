use observation::{Observation, PerceivedPosition};
use quantities::time::SimTime;
use view::{Belief, BeliefId, BeliefLocation};

/// Perception's own record of one belief: what it holds, and what it is based on. Private to
/// perception: only the `Belief` it makes reaches a frontend.
pub(crate) struct BeliefRecord {
    /// Where the thing is believed to be.
    location: BeliefLocation,
    /// When that was last observed, so an older report can't overwrite a newer one.
    when: SimTime,
}

impl BeliefRecord {
    /// A record from a first observation.
    pub(crate) fn from_observation(observation: &Observation) -> Self {
        Self {
            location: Self::location_of(observation.noticed.position),
            when: observation.when,
        }
    }

    /// Revises it with `observation`, unless the record already rests on a later one.
    pub(crate) fn revise(&mut self, observation: &Observation) {
        if observation.when >= self.when {
            *self = Self::from_observation(observation);
        }
    }

    /// The belief as a frontend sees it.
    pub(crate) fn as_belief(&self, id: BeliefId) -> Belief {
        Belief {
            id,
            location: self.location,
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
