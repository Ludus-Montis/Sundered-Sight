use super::{Feature, ObserverId, PerceivedPosition, SenseKind, Subject};

use quantities::time::SimTime;

/// What one sense reported to one observer at one moment (Decision 0021-1).
///
/// It says who saw, by which sense, when, what, where and how precisely, with the cues
/// sensed; never what the subject truly is.
#[derive(Clone, Debug, PartialEq)]
pub struct Observation {
    /// Who perceived it.
    observer: ObserverId,
    /// The sense that reported it.
    sense: SenseKind,
    /// When it was perceived, in simulation time.
    when: SimTime,
    /// What was perceived, as this observer knows it.
    subject: Subject,
    /// Where the subject seemed to be.
    position: PerceivedPosition,
    /// The cues sensed about the subject.
    features: Vec<Feature>,
}
