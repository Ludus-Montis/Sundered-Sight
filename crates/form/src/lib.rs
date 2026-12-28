//! The shapes of things and what is seen of them (Decision 0108-3): terrain regions, the
//! sampled volume a region carries, and the tops found in it (Decision 0108-1).
//!
//! Shared data between the senses, perception and the client, so one volume passes from
//! evidence to belief to update without a copy. Only shapes and what is seen of them belong
//! here.

mod look;
mod place_form;
mod region_index;
mod sampled_volume;
mod spacing;
mod top;
mod tops;
mod volume_error;
mod volume_sample;

pub use look::Look;
pub use place_form::PlaceForm;
pub use region_index::RegionIndex;
pub use sampled_volume::SampledVolume;
pub use spacing::{APRON, SAMPLES_PER_SIDE, sample_spacing};
pub use top::Top;
pub use volume_error::VolumeError;
pub use volume_sample::VolumeSample;
