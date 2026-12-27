use std::sync::Arc;

use crate::sampled_volume::SampledVolume;

#[derive(Debug, Clone, PartialEq)]
pub enum PlaceForm {
    Region(Arc<SampledVolume>),
}
