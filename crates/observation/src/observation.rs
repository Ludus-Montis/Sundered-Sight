use super::{Feature, ObserverId, PerceivedPosition, SenseKind, Subject};

use quantities::time::SimTime;

/// What one sense reported to one observer at one moment (Decision 0021-1).
///
/// It says who saw, by which sense, when, what, where and how precisely, with the cues
/// sensed; never what the subject truly is.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    /// Who perceived it.
    pub observer: ObserverId,
    /// The sense that reported it.
    pub sense: SenseKind,
    /// When it was perceived, in simulation time.
    pub when: SimTime,
    /// What was perceived, as this observer knows it.
    pub subject: Subject,
    /// Where the subject seemed to be.
    pub position: PerceivedPosition,
    /// The cues sensed about the subject.
    pub features: Vec<Feature>,
}

impl Observation {
    /// What `sense` reported to `observer` at `when`: `subject` seemed to be at `position`,
    /// with the cues in `features`.
    pub fn new(
        observer: ObserverId,
        sense: SenseKind,
        when: SimTime,
        subject: Subject,
        position: PerceivedPosition,
        features: Vec<Feature>,
    ) -> Self {
        Self {
            observer,
            sense,
            when,
            subject,
            position,
            features,
        }
    }
}
