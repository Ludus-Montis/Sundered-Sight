use std::sync::Arc;

use crate::sampled_volume::SampledVolume;

/// The form in which a place is seen or believed (Decision 0108-2). A touched surface may
/// join it (3b.2).
#[derive(Debug, Clone, PartialEq)]
pub enum PlaceForm {
    /// A terrain region, as its sampled volume, shared rather than copied.
    Region(Arc<SampledVolume>),
}
