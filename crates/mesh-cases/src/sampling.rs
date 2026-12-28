use form::{APRON, RegionIndex, SAMPLES_PER_SIDE, SampledVolume, VolumeSample, sample_spacing};
use quantities::spatial::SurfaceDistance;

use crate::shapes::{Fill, sample};

/// `region`'s sampled volume, its apron included, sampled from `fills` as the world samples
/// its terrain, in `read_block`'s order: z fastest, then y, then x. `None` only if the
/// region lies past the world's limit.
///
/// Cost: one sample of every fill at each of the region's 20³ points.
pub(crate) fn volume(fills: &[Fill], region: RegionIndex) -> Option<SampledVolume> {
    let min = region.sampled_bounds().ok()?.min();
    let spacing = sample_spacing().metres();
    let side = u32::try_from(SAMPLES_PER_SIDE + 2 * APRON).ok()?;
    let along = |start: f64, i: u32| start + f64::from(i) * spacing;
    let mut samples = Vec::new();
    for i in 0..side {
        for j in 0..side {
            for k in 0..side {
                let p = [
                    along(min.x.metres(), i),
                    along(min.y.metres(), j),
                    along(min.z.metres(), k),
                ];
                let (distance, look) = sample(fills, p, spacing);
                let distance = SurfaceDistance::from_metres(distance).ok()?;
                let look = if distance.is_solid() { look } else { None };
                samples.push(VolumeSample { distance, look });
            }
        }
    }
    SampledVolume::new(region, samples).ok()
}
