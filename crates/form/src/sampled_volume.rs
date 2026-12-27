use quantities::spatial::{WorldCoordinate, WorldPosition};

use crate::{
    region_index::RegionIndex,
    spacing::{ON_POINT, SIDE, SPACING_METRES},
    volume_error::VolumeError,
    volume_sample::VolumeSample,
};

#[derive(Debug, Clone, PartialEq)]
pub struct SampledVolume {
    region: RegionIndex,
    samples: Vec<VolumeSample>,
}

impl SampledVolume {
    pub fn new(region: RegionIndex, samples: Vec<VolumeSample>) -> Result<Self, VolumeError> {
        if samples.len() == SIDE * SIDE * SIDE {
            Ok(Self { region, samples })
        } else {
            Err(VolumeError::WrongCount)
        }
    }

    pub fn region(&self) -> RegionIndex {
        self.region
    }

    pub fn sample_at(&self, position: WorldPosition) -> Option<VolumeSample> {
        let min = self.region.sampled_bounds().ok()?.min();
        self.get(
            steps(min.x, position.x)?,
            steps(min.y, position.y)?,
            steps(min.z, position.z)?,
        )
    }

    /// z fastest, then y, then x, as `read_block` gives them; `.get`, never indexing.
    pub(crate) fn get(&self, i: usize, j: usize, k: usize) -> Option<VolumeSample> {
        if i >= SIDE || j >= SIDE || k >= SIDE {
            return None;
        }
        self.samples.get((i * SIDE + j) * SIDE + k).copied()
    }
}

/// How many samples from `from` to `to`, if `to` is a sample point 0 to 17 samples on.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "checked first: a whole number from 0 to 17"
)]
fn steps(from: WorldCoordinate, to: WorldCoordinate) -> Option<usize> {
    let steps = (to.metres() - from.metres()) / SPACING_METRES;
    let nearest = steps.round();
    let on_point = (steps - nearest).abs() < ON_POINT;
    let within = (0.0..=17.0).contains(&nearest);
    (on_point && within).then_some(nearest as usize)
}
