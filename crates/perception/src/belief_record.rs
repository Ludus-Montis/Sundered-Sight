use observation::{Observation, PerceivedPosition};
use quantities::time::SimTime;
use view::{Belief, BeliefId, BeliefLocation};

/// Perception's own record of one belief: what it holds, and what it is based on.
pub(crate) struct BeliefRecord {
    place: BeliefLocation, // reuses view's type: where the thing is believed to be
    when: SimTime,         // when that was last observed, so an older report can't win
}

impl BeliefRecord {
    /// A record from a first observation.
    pub(crate) fn from_observation(observation: &Observation) -> Self {
        // PerceivedPosition (observation's) → BeliefLocation (view's)
        let PerceivedPosition::At { at, precision } = observation.noticed.position;
        BeliefLocation::At { at, precision };
        Self {
            place: BeliefLocation {
                at: observation.noticed.position,
                precision: observation.sense,
            },
            when: observation.when,
        }
    }

    /// Revises it with a newer observation; an older one leaves it as it is.
    pub(crate) fn revise(&mut self, observation: &Observation) {}

    /// The belief as the frontend sees it.
    pub(crate) fn as_belief(&self, id: BeliefId) -> Belief {}
}
