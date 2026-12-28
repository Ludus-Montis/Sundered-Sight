use form::{APRON, Look, SAMPLES_PER_SIDE, SampledVolume};

use crate::vector::Vec3;

/// A sample's place in a region's volume: steps along x, y and z from its sampled bounds'
/// minimum, the apron included.
pub(crate) type Index = [usize; 3];
/// A sample's place as one number, z fastest, then y, then x, as the volume holds them.
pub(crate) type Flat = usize;

/// Samples along each side of a region's volume, the apron included: 20.
const SIDE: usize = SAMPLES_PER_SIDE + 2 * APRON;
/// How far apart neighbours along x, y and z are in a [`Flat`] place.
pub(crate) const STRIDES: [usize; 3] = [SIDE * SIDE, SIDE, 1];
/// The first of a region's own samples along each axis, and one past the last: 2 and 18.
pub(crate) const OWN: std::ops::Range<usize> = APRON..APRON + SAMPLES_PER_SIDE;

/// `a` moved on by `b`.
pub(crate) fn plus(a: Index, b: Index) -> Index {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// `at` as one number.
pub(crate) fn flat([i, j, k]: Index) -> Flat {
    (i * SIDE + j) * SIDE + k
}

/// A region's samples, as the mesher reads them: their distances copied once into one
/// flat run, and their looks from the volume where a face needs one.
pub(crate) struct Field<'a> {
    volume: &'a SampledVolume,
    distances: Vec<f64>,
    /// Whether it holds both a solid sample and an open one: without both, no edge crosses.
    surface: bool,
}

impl<'a> Field<'a> {
    /// Cost: one pass over the volume's 20³ samples, and their distances allocated (64 KB).
    pub(crate) fn new(volume: &'a SampledVolume) -> Self {
        let mut distances = Vec::with_capacity(SIDE * SIDE * SIDE);
        let (mut solid, mut open) = (false, false);
        for i in 0..SIDE {
            for j in 0..SIDE {
                for k in 0..SIDE {
                    // Never missing: a volume holds every sample. Air, were it so.
                    let sample = volume.get(i, j, k).map(|s| s.distance.metres());
                    let distance = sample.unwrap_or(f64::MAX);
                    solid |= distance <= 0.0;
                    open |= distance > 0.0;
                    distances.push(distance);
                }
            }
        }
        Self {
            volume,
            distances,
            surface: solid && open,
        }
    }

    /// Whether any edge could cross the surface: false for a region of only air or only
    /// solid, which then needs no pass over its cells.
    pub(crate) fn has_surface(&self) -> bool {
        self.surface
    }

    /// The signed distance at `at` in metres, negative or zero inside solid; `None` past the
    /// volume.
    pub(crate) fn distance(&self, at: Flat) -> Option<f64> {
        self.distances.get(at).copied()
    }

    /// How the sample at `at` looks, if solid.
    pub(crate) fn look(&self, [i, j, k]: Index) -> Option<Look> {
        self.volume.get(i, j, k)?.look
    }

    /// The field's gradient at `at`, by central differences, in metres a sample. Only for a
    /// sample with neighbours on every side, as every corner of a cell 1 to 17 has: past the
    /// volume's edge a neighbour in z or y would wrap into the next row.
    pub(crate) fn gradient(&self, at: Flat) -> Option<Vec3> {
        let across = |stride: usize| -> Option<f64> {
            Some(self.distance(at + stride)? - self.distance(at.checked_sub(stride)?)?)
        };
        let [x, y, z] = STRIDES;
        Some([across(x)?, across(y)?, across(z)?])
    }
}

#[cfg(test)]
#[path = "field.tests.rs"]
mod tests;
