use std::sync::Arc;

use crate::sampled_volume::SampledVolume;

/// The form in which a place is made out or believed (Decision 0108-2). A touched surface is
/// a patch belief, not a place (Decision 0130-3).
#[derive(Debug, Clone, PartialEq)]
pub enum PlaceForm {
    /// A terrain region, as its sampled volume, shared rather than copied.
    Region(Arc<SampledVolume>),
}
