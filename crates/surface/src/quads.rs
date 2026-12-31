use form::EntryIndex;

use crate::{
    cells::CellVertices,
    field::{Field, Flat, Index, OWN, STRIDES, flat, plus},
    vector::Vec3,
};

/// An axis an edge can run along: a step along it, and the [`Flat`] strides of it and the
/// two that turn counter-clockwise about it, u = along + 1 and v = along + 2, modulo 3.
struct Axis {
    unit: Index,
    along: Flat,
    u: Flat,
    v: Flat,
}

const AXES: [Axis; 3] = {
    let [x, y, z] = STRIDES;
    [
        Axis {
            unit: [1, 0, 0],
            along: x,
            u: y,
            v: z,
        },
        Axis {
            unit: [0, 1, 0],
            along: y,
            u: z,
            v: x,
        },
        Axis {
            unit: [0, 0, 1],
            along: z,
            u: x,
            v: y,
        },
    ]
};

/// Calls `quad` with the corners and palette entry of every quad of the region: one for each
/// edge that starts at one of its own samples and crosses the surface, joining the vertices of
/// the four cells around it, ordered to face from the edge's solid end into air, and taking
/// what was made out at that solid end.
///
/// Cost: one pass over the region's 16³ own samples, three edges each.
pub(crate) fn each(
    field: &Field<'_>,
    cells: &CellVertices,
    mut quad: impl FnMut([Vec3; 4], EntryIndex),
) {
    for i in OWN {
        for j in OWN {
            for k in OWN {
                let start = [i, j, k];
                for axis in &AXES {
                    if let Some((corners, entry)) = crossing(field, cells, start, axis) {
                        quad(corners, entry);
                    }
                }
            }
        }
    }
}

/// The quad across the edge from `start` along `axis`, if the surface crosses it.
fn crossing(
    field: &Field<'_>,
    cells: &CellVertices,
    start: Index,
    axis: &Axis,
) -> Option<([Vec3; 4], EntryIndex)> {
    let from = flat(start);
    let starts_solid = field.distance(from)? <= 0.0;
    if starts_solid == (field.distance(from + axis.along)? <= 0.0) {
        return None;
    }
    let (u, v) = (axis.u, axis.v);
    let around = [
        from.checked_sub(u + v)?,
        from.checked_sub(v)?,
        from,
        from.checked_sub(u)?,
    ];
    let [first, second, third, fourth] = around.map(|cell| cells.get(cell));
    let corners = [first?, second?, third?, fourth?];
    // Counter-clockwise about the axis, they face along it: from the start into the end.
    if starts_solid {
        Some((corners, field.entry(start)?))
    } else {
        let [first, second, third, fourth] = corners;
        Some((
            [fourth, third, second, first],
            field.entry(plus(start, axis.unit))?,
        ))
    }
}
