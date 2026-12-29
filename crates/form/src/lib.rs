//! The shapes of things and what is seen of them (Decision 0108-3): terrain regions, the
//! sampled volume a region carries (Decision 0108-1), and what a sense made out at each of
//! its samples, through the volume's palette of features (Decision 0110-1), colour first,
//! seen as banded OKLab (Decision 0094-2); and what touch felt, as a band of hardness
//! (Decision 0130-3).
//!
//! Shared data between the senses, perception and the client, so one volume passes from
//! evidence to belief to update without a copy. Only shapes and what is seen of them belong
//! here.

mod feature;
mod felt_hardness;
mod palette;
mod perceived_colour;
mod place_form;
mod region_index;
mod sampled_volume;
mod seen_index;
mod spacing;
mod volume_error;
mod volume_sample;

pub use feature::Feature;
pub use felt_hardness::FeltHardness;
pub use palette::{Palette, PaletteError};
pub use perceived_colour::PerceivedColour;
pub use place_form::PlaceForm;
pub use region_index::RegionIndex;
pub use sampled_volume::SampledVolume;
pub use seen_index::SeenIndex;
pub use spacing::{APRON, SAMPLES_PER_SIDE, sample_spacing};
pub use volume_error::VolumeError;
pub use volume_sample::VolumeSample;
