use std::num::NonZeroU16;

/// How finely a sense tells a property apart: how many even bands it splits the property's
/// range into (Decisions 0018-2, 0130-3). Any sense, any creature: a few for a hand's touch of
/// hardness, thousands for a measuring tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acuity {
    bands: NonZeroU16,
}

impl Acuity {
    /// An acuity that tells `bands` bands apart.
    pub fn new(bands: NonZeroU16) -> Self {
        Self { bands }
    }

    /// How many bands it tells apart.
    pub fn bands(self) -> NonZeroU16 {
        self.bands
    }
}
