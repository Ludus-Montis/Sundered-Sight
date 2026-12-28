use crate::vector::{Vec3, add, cross, dot, scale};

/// How strongly a cell's vertex is pulled toward its crossings' mean, so a flat face, whose
/// planes leave it free to slide, stays put (Decision 0117-1).
const PULL: f64 = 0.05;

/// The planes through a cell's crossings, gathered for a least-squares fit of the point
/// that lies nearest all of them. Points are in the cell's own coordinates, 0 to 1 a side.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Planes {
    /// The sum of each normal's outer product with itself.
    normals: [Vec3; 3],
    /// The sum of each normal scaled by its plane's offset, `n · p`.
    offsets: Vec3,
    /// The sum of the crossings, and how many.
    sum: Vec3,
    count: u32,
}

impl Planes {
    /// Adds the plane through `point` facing `normal` (unit length, or zero for none).
    pub(crate) fn add(&mut self, point: Vec3, normal: Vec3) {
        let offset = dot(normal, point);
        let [x, y, z] = self.normals;
        self.normals = [
            add(x, scale(normal, normal[0])),
            add(y, scale(normal, normal[1])),
            add(z, scale(normal, normal[2])),
        ];
        self.offsets = add(self.offsets, scale(normal, offset));
        self.sum = add(self.sum, point);
        self.count += 1;
    }

    /// The point nearest every plane, pulled toward the crossings' mean, clamped to the
    /// cell; `None` with no crossings.
    pub(crate) fn fit(&self) -> Option<Vec3> {
        if self.count == 0 {
            return None;
        }
        let mean = scale(self.sum, 1.0 / f64::from(self.count));
        let [row_x, row_y, row_z] = self.normals;
        let system = [
            add(row_x, [PULL, 0.0, 0.0]),
            add(row_y, [0.0, PULL, 0.0]),
            add(row_z, [0.0, 0.0, PULL]),
        ];
        let target = add(scale(mean, PULL), self.offsets);
        Some(
            solve(system, target)
                .unwrap_or(mean)
                .map(|v| v.clamp(0.0, 1.0)),
        )
    }
}

/// `x` such that `m x = b`, by Cramer's rule, or `None` if `m` is singular. The pull makes
/// `m` positive definite, so it never is in practice.
fn solve(m: [Vec3; 3], b: Vec3) -> Option<Vec3> {
    let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = m;
    let [b0, b1, b2] = b;
    let det = det3([[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]]);
    if det.abs() < 1e-12 {
        return None;
    }
    Some([
        det3([[b0, m01, m02], [b1, m11, m12], [b2, m21, m22]]) / det,
        det3([[m00, b0, m02], [m10, b1, m12], [m20, b2, m22]]) / det,
        det3([[m00, m01, b0], [m10, m11, b1], [m20, m21, b2]]) / det,
    ])
}

fn det3([top, middle, bottom]: [Vec3; 3]) -> f64 {
    dot(top, cross(middle, bottom))
}

#[cfg(test)]
#[path = "fit.tests.rs"]
mod tests;
