use form::{Feature, RegionIndex, SampledVolume, VolumeSample, sample_spacing};
use quantities::spatial::{WorldCoordinate, WorldPosition};

use crate::patches::nearby;

/// The believed volumes of a point's region and the 26 around it, to read their samples by
/// where they are: what perception reaches of a surface from a patch (spec 0130, 3b.3b).
pub(crate) struct Surfaces<'a> {
    volumes: Vec<(RegionIndex, &'a SampledVolume)>,
}

/// A sample point, as whole sample spacings from the origin on each axis: exact, so samples
/// two regions both carry are one point.
pub(crate) type Step = [i64; 3];

impl<'a> Surfaces<'a> {
    /// The volumes `believed` gives of `at`'s region and its neighbours.
    ///
    /// Cost: 27 lookups, and one small allocation.
    pub(crate) fn around(
        at: WorldPosition,
        believed: impl Fn(RegionIndex) -> Option<&'a SampledVolume>,
    ) -> Self {
        let volumes = nearby(RegionIndex::containing(at))
            .filter_map(|region| Some((region, believed(region)?)))
            .collect();
        Self { volumes }
    }

    /// The sample at `step`, from the region that owns it, and what was made out there.
    pub(crate) fn sample(&self, step: Step) -> Option<(VolumeSample, &'a [Feature])> {
        let at = position(step)?;
        let region = RegionIndex::containing(at);
        let (_, volume) = self.volumes.iter().find(|(held, _)| *held == region)?;
        let sample = volume.sample_at(at)?;
        Some((sample, volume.palette().features(sample.entry)?))
    }

    /// The solid sample nearest `at`, within one spacing, and what was made out there: the
    /// look a contact at `at` meets.
    ///
    /// Cost: at most 4³ samples read.
    pub(crate) fn solid_nearest(&self, at: WorldPosition) -> Option<(Step, &'a [Feature])> {
        let spacing = sample_spacing().metres();
        let axis = |coordinate: WorldCoordinate| {
            let metres = coordinate.metres();
            steps_of(metres - spacing)..=steps_of(metres + spacing).saturating_add(1)
        };
        let mut best: Option<(f64, Step, &[Feature])> = None;
        for x in axis(at.x) {
            for y in axis(at.y) {
                for z in axis(at.z) {
                    let step = [x, y, z];
                    let Some((sample, features)) = self.sample(step) else {
                        continue;
                    };
                    let Some(distance) = position(step).map(|p| p.distance_to(at).metres()) else {
                        continue;
                    };
                    let nearer = best.is_none_or(|(held, _, _)| distance < held);
                    if sample.distance.is_solid() && distance <= spacing && nearer {
                        best = Some((distance, step, features));
                    }
                }
            }
        }
        best.map(|(_, step, features)| (step, features))
    }
}

/// Where `step` is.
pub(crate) fn position(step: Step) -> Option<WorldPosition> {
    let spacing = sample_spacing().metres();
    #[expect(
        clippy::cast_precision_loss,
        reason = "steps within the world are far below 2^53"
    )]
    let axis = |steps: i64| WorldCoordinate::from_metres(steps as f64 * spacing).ok();
    let [x, y, z] = step;
    Some(WorldPosition::new(axis(x)?, axis(y)?, axis(z)?))
}

/// The whole number of spacings at or below `metres`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "`as` saturates, and coordinates in the world fit in i64"
)]
fn steps_of(metres: f64) -> i64 {
    (metres / sample_spacing().metres()).floor() as i64
}

#[cfg(test)]
#[path = "surfaces.tests.rs"]
mod tests;
