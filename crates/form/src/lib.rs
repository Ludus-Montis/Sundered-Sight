//! The shapes of things and what is seen of them (Decision 0108-3): terrain regions, the
//! sampled volume a region carries (Decision 0108-1), and what a sense made out at each of
//! its samples, through the volume's palette of features (Decision 0110-1), colour first,
//! seen as banded OKLab (Decision 0094-2); and where a sense placed a property on its range, as
//! bands (Decision 0130-3); and a body's shape and pose (spec 0184, 4.2).
//!
//! Shared data between the senses, perception and the client, so one volume passes from
//! evidence to belief to update without a copy. Only shapes and what is seen of them belong
//! here.

mod bands;
mod body;
mod entry_index;
mod feature;
mod palette;
mod perceived_colour;
mod place_form;
mod property;
mod region_index;
mod sampled_volume;
mod spacing;
mod volume_error;
mod volume_sample;

pub use bands::Bands;
pub use body::{
    BodyPart, BodyShape, BodyShapeError, Element, PartId, Placement, Placements, Pose, PoseError,
    Shape,
};
pub use entry_index::EntryIndex;
pub use feature::Feature;
pub use palette::{Palette, PaletteError};
pub use perceived_colour::PerceivedColour;
pub use place_form::PlaceForm;
pub use property::Property;
pub use region_index::RegionIndex;
pub use sampled_volume::SampledVolume;
/// Which sense, from its own crate so the simulation can name it too (Decision 0169-6).
pub use sense_kind::SenseKind;
pub use spacing::{APRON, SAMPLES_PER_SIDE, sample_spacing};
pub use volume_error::VolumeError;
pub use volume_sample::VolumeSample;
