use quantities::spatial::{WorldCoordinate, WorldPosition};

use crate::{
    Palette,
    region_index::RegionIndex,
    spacing::{ON_POINT, SIDE, SPACING_METRES},
    volume_error::VolumeError,
    volume_sample::VolumeSample,
};

/// What a region is seen as: a sample at every point of its sampled bounds, its 16³ and a
/// two-sample apron copied from its neighbours, 20³ in all (Decisions 0108-1, 0117-1). Its
/// samples are held in `Terrain::read_block`'s order: z fastest, then y, then x. Each names
/// an entry of its palette, what was made out there (Decision 0110-1).
#[derive(Debug, Clone, PartialEq)]
pub struct SampledVolume {
    region: RegionIndex,
    samples: Vec<VolumeSample>,
    palette: Palette,
}

impl SampledVolume {
    /// The volume of `region`, from its samples in order and the palette they name.
    ///
    /// Cost: one pass over the samples, checking each names an entry of the palette.
    ///
    /// # Errors
    /// - [`VolumeError::WrongCount`] unless there are exactly 20³ samples.
    /// - [`VolumeError::UnknownEntry`] if a sample names an entry the palette lacks.
    pub fn new(
        region: RegionIndex,
        samples: Vec<VolumeSample>,
        palette: Palette,
    ) -> Result<Self, VolumeError> {
        if samples.len() != SIDE * SIDE * SIDE {
            return Err(VolumeError::WrongCount);
        }
        if samples.iter().any(|s| palette.features(s.entry).is_none()) {
            return Err(VolumeError::UnknownEntry);
        }
        Ok(Self {
            region,
            samples,
            palette,
        })
    }

    /// Which region it is.
    pub fn region(&self) -> RegionIndex {
        self.region
    }

    /// What its samples name: the sets of features made out in it.
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    /// The sample at `position`, if it is one of this volume's sample points; `None` between
    /// them or outside its sampled bounds.
    pub fn sample_at(&self, position: WorldPosition) -> Option<VolumeSample> {
        let min = self.region.sampled_bounds().ok()?.min();
        self.get(
            steps(min.x, position.x)?,
            steps(min.y, position.y)?,
            steps(min.z, position.z)?,
        )
    }

    /// Every sample, in `read_block`'s order: z fastest, then y, then x, 20³ in all. For a
    /// mesher that scans them whole; the same samples [`SampledVolume::get`] finds by index.
    pub fn samples(&self) -> &[VolumeSample] {
        &self.samples
    }

    /// The sample `i`, `j`, `k` steps along x, y and z from the sampled bounds' minimum, its
    /// apron included (0 to 19 on each axis); `None` past the last. The same samples as
    /// [`SampledVolume::sample_at`], found by index, for a mesher's walk over the grid.
    pub fn get(&self, i: usize, j: usize, k: usize) -> Option<VolumeSample> {
        if i >= SIDE || j >= SIDE || k >= SIDE {
            return None;
        }
        // z fastest, then y, then x, as `read_block` gives them; `.get`, never indexing.
        self.samples.get((i * SIDE + j) * SIDE + k).copied()
    }
}

/// How many samples from `from` to `to`, if `to` is a sample point 0 to 19 samples on.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "checked first: a whole number from 0 to 19"
)]
fn steps(from: WorldCoordinate, to: WorldCoordinate) -> Option<usize> {
    let steps = (to.metres() - from.metres()) / SPACING_METRES;
    let nearest = steps.round();
    let on_point = (steps - nearest).abs() < ON_POINT;
    #[expect(clippy::cast_precision_loss, reason = "19 converts to f64 exactly")]
    let last = (SIDE - 1) as f64;
    let within = (0.0..=last).contains(&nearest);
    (on_point && within).then_some(nearest as usize)
}

#[cfg(test)]
#[path = "sampled_volume.tests.rs"]
mod tests;
