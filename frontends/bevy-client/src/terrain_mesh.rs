//! A region's terrain mesh, by uniform Dual Contouring (Decision 0117-1; spec 0006, 3a.6),
//! written straight into Bevy's mesh buffers.
//!
//! Each cell the surface passes through gets one vertex, the point that best fits the planes
//! at its crossings. Each crossed edge that starts at the region's own samples gets one quad
//! joining the four cells around it, coloured by the look of its solid end. A region draws
//! only the edges that start at its own samples, so no seam is drawn twice; both regions at
//! a seam fit the same cell from the same samples in the same order, so seams close.
//!
//! Cost per region: one pass over its 20³ samples into flat `f32` and solid buffers, one
//! over its 17³ cells and one over its 16³ × 3 edges, all linear in the region's samples.
//! It allocates those buffers (about 110 KB) and the mesh's own, sized exactly before they
//! are filled.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use form::{APRON, Look, SAMPLES_PER_SIDE, SampledVolume, sample_spacing};

/// Samples along each side of a region's volume: its own and the apron on both sides.
const SIDE: usize = SAMPLES_PER_SIDE + 2 * APRON;
/// The first and last cell, by the sample at its low corner: every cell whose corners all
/// have a neighbour on each side, so central differences can be taken at each corner.
const FIRST_CELL: usize = 1;
const LAST_CELL: usize = SIDE - 3;
/// Cells along each side, `FIRST_CELL..=LAST_CELL`.
const CELLS: usize = LAST_CELL - FIRST_CELL + 1;
/// How strongly a cell's vertex is pulled toward its crossings' mean, so a flat face stays.
const PULL: f32 = 0.05;

/// A cell's 8 corners, as offsets (x, y, z) from its low corner.
const CORNERS: [[usize; 3]; 8] = {
    let mut corners = [[0; 3]; 8];
    let mut c = 0;
    while c < 8 {
        corners[c] = [(c >> 2) & 1, (c >> 1) & 1, c & 1];
        c += 1;
    }
    corners
};
/// A cell's 12 edges, as pairs of `CORNERS` that differ on one axis.
const EDGES: [[usize; 2]; 12] = [
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
    [0, 2],
    [1, 3],
    [4, 6],
    [5, 7],
    [0, 1],
    [2, 3],
    [4, 5],
    [6, 7],
];

/// The look's colour, linear RGBA (spec 0006, 3a.6).
fn colour(look: Look) -> [f32; 4] {
    match look {
        Look::Earthy => [0.62, 0.42, 0.24, 1.0],
        Look::Stony => [0.78, 0.78, 0.74, 1.0],
    }
}

/// The whole surface of `volume`'s region, in Bevy's axes (world x, z, −y), metres, flat
/// shaded, four vertices a quad. A region with no surface gives a mesh with no vertices.
pub fn terrain_mesh(volume: &SampledVolume) -> Mesh {
    let mut buffers = Buffers::default();
    if let Some(field) = Field::of(volume) {
        field.mesh_into(&mut buffers);
    }
    buffers.into_mesh()
}

/// A volume's samples, read once into flat buffers indexed `(i * SIDE + j) * SIDE + k`.
struct Field<'a> {
    volume: &'a SampledVolume,
    distance: Vec<f32>,
    solid: Vec<bool>,
    /// The world position of sample (0, 0, 0), in metres.
    min: [f64; 3],
    spacing: f32,
}

impl<'a> Field<'a> {
    /// The field of `volume`, or `None` if it has no surface or is out of the world.
    fn of(volume: &'a SampledVolume) -> Option<Self> {
        let samples = volume.samples();
        let mut distance = Vec::with_capacity(samples.len());
        let mut solid = Vec::with_capacity(samples.len());
        let (mut any_solid, mut any_air) = (false, false);
        for sample in samples {
            #[expect(clippy::cast_possible_truncation, reason = "Bevy draws in f32")]
            let d = sample.distance.metres() as f32;
            // Solid as sight says, in f64: a tiny distance rounds to zero in f32.
            let s = sample.distance.is_solid();
            any_solid |= s;
            any_air |= !s;
            distance.push(d);
            solid.push(s);
        }
        if !(any_solid && any_air) || samples.len() != SIDE * SIDE * SIDE {
            return None;
        }
        let min = volume.region().sampled_bounds().ok()?.min();
        #[expect(clippy::cast_possible_truncation, reason = "0.25 m is exact in f32")]
        let spacing = sample_spacing().metres() as f32;
        Some(Self {
            volume,
            distance,
            solid,
            min: [min.x.metres(), min.y.metres(), min.z.metres()],
            spacing,
        })
    }

    fn mesh_into(&self, buffers: &mut Buffers) {
        let quads = self.count_quads();
        if quads == 0 {
            return;
        }
        buffers.reserve(quads);
        let vertices = self.cell_vertices();
        self.emit_quads(&vertices, buffers);
    }

    fn d(&self, [i, j, k]: [usize; 3]) -> f32 {
        self.distance[at(i, j, k)]
    }

    fn is_solid(&self, [i, j, k]: [usize; 3]) -> bool {
        self.solid[at(i, j, k)]
    }

    /// The field's gradient at a sample, by central differences: it reads one sample on each
    /// side, which the two-sample apron provides at every cell corner.
    fn gradient(&self, [i, j, k]: [usize; 3]) -> [f32; 3] {
        [
            self.d([i + 1, j, k]) - self.d([i - 1, j, k]),
            self.d([i, j + 1, k]) - self.d([i, j - 1, k]),
            self.d([i, j, k + 1]) - self.d([i, j, k - 1]),
        ]
    }

    /// How many quads the region draws: one per crossed edge starting at its own samples.
    fn count_quads(&self) -> usize {
        let mut quads = 0;
        for_own_edges(|start, next, _| {
            quads += usize::from(self.is_solid(start) != self.is_solid(next));
        });
        quads
    }

    /// Each cell's vertex in Bevy's axes, indexed by `cell_at`; cells without a surface keep
    /// a zero that no quad reads.
    fn cell_vertices(&self) -> Vec<[f32; 3]> {
        let mut vertices = vec![[0.0; 3]; CELLS * CELLS * CELLS];
        for i in FIRST_CELL..=LAST_CELL {
            for j in FIRST_CELL..=LAST_CELL {
                for k in FIRST_CELL..=LAST_CELL {
                    if let Some(fit) = self.fit_cell([i, j, k]) {
                        vertices[cell_at([i, j, k])] = self.to_bevy([i, j, k], fit);
                    }
                }
            }
        }
        vertices
    }

    /// The point within cell `low` (0 to 1 on each axis) that best fits the planes at its
    /// crossings, or `None` if the surface doesn't pass through it.
    fn fit_cell(&self, low: [usize; 3]) -> Option<[f32; 3]> {
        let corner = |c: usize| {
            let o = CORNERS[c];
            [low[0] + o[0], low[1] + o[1], low[2] + o[2]]
        };
        let mut planes = Planes::default();
        for [a, b] in EDGES {
            let (ca, cb) = (corner(a), corner(b));
            if self.is_solid(ca) == self.is_solid(cb) {
                continue;
            }
            let (va, vb) = (self.d(ca), self.d(cb));
            // Where the surface crosses the edge; halfway if both ends round to zero.
            let t = if va == vb { 0.5 } else { va / (va - vb) };
            let (oa, ob) = (CORNERS[a].map(as_f32), CORNERS[b].map(as_f32));
            let point = std::array::from_fn(|r| oa[r] + (ob[r] - oa[r]) * t);
            let (ga, gb) = (self.gradient(ca), self.gradient(cb));
            let normal = normalised(std::array::from_fn(|r| ga[r] + (gb[r] - ga[r]) * t));
            planes.add(point, normal);
        }
        planes.fit()
    }

    /// Cell `low`'s vertex at `fit` within it, in Bevy's axes. The cell's corner is exact in
    /// world metres, so both regions at a seam put a shared cell's vertex at the same place.
    fn to_bevy(&self, low: [usize; 3], fit: [f32; 3]) -> [f32; 3] {
        let world: [f32; 3] = std::array::from_fn(|r| {
            #[expect(clippy::cast_precision_loss, reason = "a sample index below 20")]
            let corner = self.min[r] + low[r] as f64 * f64::from(self.spacing);
            #[expect(clippy::cast_possible_truncation, reason = "Bevy draws in f32")]
            let corner = corner as f32;
            corner + fit[r] * self.spacing
        });
        [world[0], world[2], -world[1]]
    }

    /// One quad for each crossed edge that starts at the region's own samples, facing from
    /// its solid end to its air end.
    fn emit_quads(&self, vertices: &[[f32; 3]], buffers: &mut Buffers) {
        for_own_edges(|start, next, axis| {
            let start_solid = self.is_solid(start);
            if start_solid == self.is_solid(next) {
                return;
            }
            let solid_end = if start_solid { start } else { next };
            let look = self.look_at(solid_end);
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            // The four cells around the edge, counter-clockwise about `axis`.
            let mut quad = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(du, dv)| {
                let mut cell = start;
                cell[u] -= 1 - du;
                cell[v] -= 1 - dv;
                vertices[cell_at(cell)]
            });
            if !start_solid {
                quad.reverse();
            }
            buffers.push_quad(quad, look);
        });
    }

    /// The look of a solid sample; one seen as solid with no look is drawn as rock.
    fn look_at(&self, [i, j, k]: [usize; 3]) -> Look {
        self.volume.samples()[at(i, j, k)]
            .look
            .unwrap_or(Look::Stony)
    }
}

/// Calls `visit(start, next, axis)` for every edge that starts at one of the region's own
/// samples, `next` one sample on along `axis`.
fn for_own_edges(mut visit: impl FnMut([usize; 3], [usize; 3], usize)) {
    for i in APRON..APRON + SAMPLES_PER_SIDE {
        for j in APRON..APRON + SAMPLES_PER_SIDE {
            for k in APRON..APRON + SAMPLES_PER_SIDE {
                let start = [i, j, k];
                for axis in 0..3 {
                    let mut next = start;
                    next[axis] += 1;
                    visit(start, next, axis);
                }
            }
        }
    }
}

/// A sample's place in the flat buffers: z fastest, then y, then x.
fn at(i: usize, j: usize, k: usize) -> usize {
    (i * SIDE + j) * SIDE + k
}

/// A cell's place among the cell vertices, by the sample at its low corner.
fn cell_at([i, j, k]: [usize; 3]) -> usize {
    ((i - FIRST_CELL) * CELLS + (j - FIRST_CELL)) * CELLS + (k - FIRST_CELL)
}

#[expect(clippy::cast_precision_loss, reason = "a corner offset is 0 or 1")]
fn as_f32(offset: usize) -> f32 {
    offset as f32
}

fn normalised(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if length > 0.0 {
        v.map(|c| c / length)
    } else {
        [0.0; 3]
    }
}

/// The planes through one cell's crossings, gathered for a least-squares fit pulled toward
/// their mean: `M x = b`, with `M = PULL·I + Σ n nᵀ` and `b = PULL·mean + Σ n (n·p)`.
#[derive(Default)]
struct Planes {
    m: [[f32; 3]; 3],
    b: [f32; 3],
    sum: [f32; 3],
    count: u8,
}

impl Planes {
    fn add(&mut self, point: [f32; 3], normal: [f32; 3]) {
        let dot = normal[0] * point[0] + normal[1] * point[1] + normal[2] * point[2];
        for ((row, b), n) in self.m.iter_mut().zip(&mut self.b).zip(normal) {
            *b += n * dot;
            for (m, q) in row.iter_mut().zip(normal) {
                *m += n * q;
            }
        }
        for (sum, p) in self.sum.iter_mut().zip(point) {
            *sum += p;
        }
        self.count += 1;
    }

    /// The best-fitting point, clamped to the cell, or `None` with no crossings.
    fn fit(&self) -> Option<[f32; 3]> {
        if self.count == 0 {
            return None;
        }
        let mean = self.sum.map(|s| s / f32::from(self.count));
        let mut m = self.m;
        let mut b = self.b;
        for (r, row) in m.iter_mut().enumerate() {
            row[r] += PULL;
        }
        for (br, mr) in b.iter_mut().zip(mean) {
            *br += mr * PULL;
        }
        // Never singular: M is PULL·I plus a sum of n nᵀ, so its determinant is at least
        // PULL³. Cramer's rule: each axis is the determinant with its column replaced by b.
        let det = det3(m);
        Some(std::array::from_fn(|c| {
            let mut mc = m;
            for (row, br) in mc.iter_mut().zip(b) {
                row[c] = br;
            }
            (det3(mc) / det).clamp(0.0, 1.0)
        }))
    }
}

fn det3(m: [[f32; 3]; 3]) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
}

/// The mesh's buffers, filled four vertices and six indices a quad.
#[derive(Default)]
struct Buffers {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Buffers {
    fn reserve(&mut self, quads: usize) {
        self.positions.reserve_exact(quads * 4);
        self.normals.reserve_exact(quads * 4);
        self.colours.reserve_exact(quads * 4);
        self.indices.reserve_exact(quads * 6);
    }

    /// A quad of its own four vertices, as triangles (0, 1, 2) and (0, 2, 3), with one normal:
    /// that of its diagonals, so a quad that isn't flat still faces the right way.
    fn push_quad(&mut self, quad: [[f32; 3]; 4], look: Look) {
        let first = u32::try_from(self.positions.len()).unwrap_or(u32::MAX);
        let d1 = sub(quad[2], quad[0]);
        let d2 = sub(quad[3], quad[1]);
        let normal = normalised(cross(d1, d2));
        let colour = colour(look);
        self.positions.extend_from_slice(&quad);
        self.normals.extend_from_slice(&[normal; 4]);
        self.colours.extend_from_slice(&[colour; 4]);
        self.indices
            .extend_from_slice(&[first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    fn into_mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
