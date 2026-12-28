use form::{APRON, SAMPLES_PER_SIDE};

use crate::{
    field::{Field, Flat, Index, STRIDES, flat},
    fit::Planes,
    vector::{Vec3, add, lerp, normalised, scale},
};

/// A cell's eight corners, as steps from its lowest: corner `c` is `c >> 2 & 1`,
/// `c >> 1 & 1`, `c & 1` along x, y and z.
const CORNERS: [Vec3; 8] = [
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 1.0],
    [0.0, 1.0, 0.0],
    [0.0, 1.0, 1.0],
    [1.0, 0.0, 0.0],
    [1.0, 0.0, 1.0],
    [1.0, 1.0, 0.0],
    [1.0, 1.0, 1.0],
];
/// The same corners as [`Flat`] steps from the lowest.
const CORNER_STEPS: [Flat; 8] = {
    let [x, y, z] = STRIDES;
    [0, z, y, y + z, x, x + z, x + y, x + y + z]
};
/// A cell's twelve edges, as the pairs of its corners that differ on one axis.
const EDGES: [(usize, usize); 12] = [
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
];
/// The cells a region can need: those with a corner among its own samples, by their lowest
/// corner, from one before its first own sample to its last: 1 to 17, 17 a side.
const FIRST: usize = APRON - 1;
const LAST: usize = APRON + SAMPLES_PER_SIDE - 1;

/// Marks a cell the surface doesn't cross in [`CellVertices`]' slots.
const NONE: u32 = u32::MAX;
/// Slots for every sample of a volume, one a cell by its lowest corner: 20³.
const SLOTS: usize = STRIDES[0] * (SAMPLES_PER_SIDE + 2 * APRON);

/// Where the surface passes through each of a region's cells: one vertex a cell it crosses,
/// in world metres. A table of slots by the cell's lowest corner (32 KB, small enough not to
/// be a fresh mapping of memory) points into the vertices of only the cells crossed.
pub(crate) struct CellVertices {
    slots: Vec<u32>,
    vertices: Vec<Vec3>,
}

impl CellVertices {
    /// Every cell's vertex, for the region whose sampled bounds start at `min` metres,
    /// `spacing` apart.
    ///
    /// Cost: one pass over the 17³ cells; a 20³ table of `u32` and a vertex a crossed cell
    /// allocated.
    pub(crate) fn of(field: &Field<'_>, min: Vec3, spacing: f64) -> Self {
        let mut slots = vec![NONE; SLOTS];
        let mut vertices = Vec::with_capacity(SLOTS / 8);
        for i in FIRST..=LAST {
            for j in FIRST..=LAST {
                for k in FIRST..=LAST {
                    let cell = [i, j, k];
                    let (Some(within), Some(slot), Ok(next)) = (
                        cell_vertex(field, flat(cell)),
                        slots.get_mut(flat(cell)),
                        u32::try_from(vertices.len()),
                    ) else {
                        continue;
                    };
                    // The cell's corner first, so two regions place it alike.
                    let corner = add(min, scale(steps(cell), spacing));
                    vertices.push(add(corner, scale(within, spacing)));
                    *slot = next;
                }
            }
        }
        Self { slots, vertices }
    }

    /// How many cells the surface crosses.
    pub(crate) fn len(&self) -> usize {
        self.vertices.len()
    }

    /// The vertex of the cell whose lowest corner is `cell`, if the surface crosses it.
    pub(crate) fn get(&self, cell: Flat) -> Option<Vec3> {
        let vertex = usize::try_from(*self.slots.get(cell)?).ok()?;
        self.vertices.get(vertex).copied()
    }
}

/// Where in `cell`, 0 to 1 on each axis, its vertex lies: the best fit to the planes at its
/// crossings, or `None` if no edge of it crosses the surface.
fn cell_vertex(field: &Field<'_>, cell: Flat) -> Option<Vec3> {
    let values = at_corners(cell, |corner| field.distance(corner))?;
    let solid = values.iter().filter(|&&v| v <= 0.0).count();
    if solid == 0 || solid == CORNERS.len() {
        return None;
    }
    let gradients = at_corners(cell, |corner| field.gradient(corner))?;
    let mut planes = Planes::default();
    for &(a, b) in &EDGES {
        let (Some(&va), Some(&vb)) = (values.get(a), values.get(b)) else {
            continue;
        };
        if (va <= 0.0) == (vb <= 0.0) {
            continue;
        }
        let t = va / (va - vb);
        let (Some(&ca), Some(&cb), Some(&ga), Some(&gb)) = (
            CORNERS.get(a),
            CORNERS.get(b),
            gradients.get(a),
            gradients.get(b),
        ) else {
            continue;
        };
        let normal = normalised(lerp(ga, gb, t)).unwrap_or_default();
        planes.add(lerp(ca, cb, t), normal);
    }
    planes.fit()
}

/// `read` at each of `cell`'s corners, or `None` if any is missing. A loop, not an array's
/// `map` of options, which the compiler leaves uninlined.
fn at_corners<T: Copy + Default>(cell: Flat, read: impl Fn(Flat) -> Option<T>) -> Option<[T; 8]> {
    let mut found = [T::default(); 8];
    for (slot, step) in found.iter_mut().zip(CORNER_STEPS) {
        *slot = read(cell + step)?;
    }
    Some(found)
}

/// An index as steps along each axis, in f64.
#[expect(
    clippy::cast_precision_loss,
    reason = "indices within a region's volume (below 20) convert to f64 exactly"
)]
fn steps(at: Index) -> Vec3 {
    at.map(|v| v as f64)
}

#[cfg(test)]
#[path = "cells.tests.rs"]
mod tests;
