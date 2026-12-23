use super::{Feature, PerceivedPosition, Subject};

/// What a sense makes out of one thing: the part of an observation that is the sense's own.
#[derive(Clone, Debug, PartialEq)]
pub struct Noticed {
    /// What was noticed, as this observer knows it.
    pub subject: Subject,
    /// Where the subject seemed to be.
    pub position: PerceivedPosition,
    /// The cues sensed about the subject.
    pub features: Vec<Feature>,
}
