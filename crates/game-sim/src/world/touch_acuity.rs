use std::num::NonZeroU16;

/// How finely a creature's touch tells hardness apart: how many even bands it splits the
/// hardness scale into (Decisions 0018-2, 0130-3). A few for a hand, thousands for a
/// measuring tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TouchAcuity {
    bands: NonZeroU16,
}

impl TouchAcuity {
    /// A touch that tells `bands` bands apart.
    pub fn new(bands: NonZeroU16) -> Self {
        Self { bands }
    }

    /// How many bands it tells apart.
    pub fn bands(self) -> NonZeroU16 {
        self.bands
    }
}
