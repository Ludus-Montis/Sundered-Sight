use form::{EntryIndex, SAMPLES_PER_SIDE, SampledVolume, sample_spacing};

use crate::{
    cells::CellVertices,
    field::{Field, has_surface},
    point::{SurfaceNormal, SurfacePoint},
    quads,
    vector::{Vec3, cross, dot, normalised, sub},
};

/// The most points one region's surface can hold: four a quad, and at most one quad for each
/// of the three edges that start at each of its own samples. A region is meshed alone, so
/// this bounds every surface however large the world grows.
const MOST_POINTS: usize = 4 * 3 * SAMPLES_PER_SIDE * SAMPLES_PER_SIDE * SAMPLES_PER_SIDE;
// Every point is numbered by a `u32` index: a region too large for that fails the build.
const _: () = assert!(MOST_POINTS <= u32::MAX as usize);

/// The two ways to cut a quad into triangles, by its corners: across corners 0 and 2, or
/// across 1 and 3.
const SPLITS: [[u32; 6]; 2] = [[0, 1, 2, 0, 2, 3], [1, 2, 3, 1, 3, 0]];

/// A region's whole surface, as quads (Decision 0117-1). Laid out as a frontend draws it:
/// four points a quad, each with the quad's own normal, so faces are flat and colours never
/// blend; one palette entry a quad; two triangles a quad, as indices into its points. Each
/// quad faces from solid into air, its triangles counter-clockwise from the front.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Surface {
    points: Vec<SurfacePoint>,
    normals: Vec<SurfaceNormal>,
    entries: Vec<EntryIndex>,
    indices: Vec<u32>,
}

/// A [`Surface`] taken apart, so a frontend can move its buffers into its own mesh: four
/// points, four normals and six indices a quad, one palette entry a quad.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceParts {
    /// Each quad's four corners, in order.
    pub points: Vec<SurfacePoint>,
    /// Each point's normal: its quad's own.
    pub normals: Vec<SurfaceNormal>,
    /// Each quad's entry of its volume's palette: what was made out at the solid behind it.
    pub entries: Vec<EntryIndex>,
    /// The triangles, as indices into `points`: two a quad, among its own four.
    pub indices: Vec<u32>,
}

impl Surface {
    /// The surface of `volume`'s region, from its samples alone: a quad for each edge that
    /// starts at one of the region's own samples and crosses the surface, so two regions
    /// never draw the same face, and their seams close. Empty for a region of only air or
    /// only solid, or one past the world's limit.
    ///
    /// Cost: linear in the volume's 20³ samples. A region of only air or only solid stops
    /// after one scan of them, allocating nothing. Otherwise it allocates their distances
    /// (64 KB), a table of its cells (32 KB) and their vertices, all freed before it returns,
    /// and the surface's own buffers.
    pub fn of(volume: &SampledVolume) -> Self {
        if !has_surface(volume) {
            return Self::default();
        }
        let Ok(bounds) = volume.region().sampled_bounds() else {
            return Self::default();
        };
        let min = bounds.min();
        let min = [min.x.metres(), min.y.metres(), min.z.metres()];
        let field = Field::new(volume);
        let cells = CellVertices::of(&field, min, sample_spacing().metres());
        // About as many quads as cells crossed, on a closed surface.
        let mut surface = Self::with_capacity(cells.len());
        quads::each(&field, &cells, |corners, entry| {
            surface.push(corners, entry);
        });
        surface
    }

    /// Each quad's four corners, in order.
    pub fn points(&self) -> &[SurfacePoint] {
        &self.points
    }

    /// Each point's normal: its quad's own.
    pub fn normals(&self) -> &[SurfaceNormal] {
        &self.normals
    }

    /// Each quad's entry of its volume's palette: what was made out at the solid behind it.
    /// Read it from that volume's own palette.
    pub fn entries(&self) -> &[EntryIndex] {
        &self.entries
    }

    /// The triangles to draw, as indices into [`Surface::points`]: two a quad, among its own
    /// four corners, cut across whichever diagonal keeps both facing the quad's way.
    pub fn indices(&self) -> &[u32] {
        &self.indices
    }

    /// Its buffers, moved out.
    pub fn into_parts(self) -> SurfaceParts {
        SurfaceParts {
            points: self.points,
            normals: self.normals,
            entries: self.entries,
            indices: self.indices,
        }
    }

    /// Adds the quad through `corners`, in order, which faces the way they turn.
    fn push(&mut self, corners: [Vec3; 4], entry: EntryIndex) {
        let [a, b, c, d] = corners;
        // Across its diagonals: the quad's own normal, even where it is not flat.
        let Some(normal) = normalised(cross(sub(c, a), sub(d, b))) else {
            return;
        };
        // Never fails: a surface holds at most `MOST_POINTS`, which fits in `u32`.
        let Ok(first) = u32::try_from(self.points.len()) else {
            return;
        };
        self.indices
            .extend(cut(corners, normal).map(|corner| first + corner));
        self.points.extend(corners.map(SurfacePoint::from_metres));
        self.normals.extend([SurfaceNormal::from_unit(normal); 4]);
        self.entries.push(entry);
    }

    /// An empty surface with room for `quads` quads.
    fn with_capacity(quads: usize) -> Self {
        Self {
            points: Vec::with_capacity(4 * quads),
            normals: Vec::with_capacity(4 * quads),
            entries: Vec::with_capacity(quads),
            indices: Vec::with_capacity(6 * quads),
        }
    }
}

/// How to cut the quad through `corners` into two triangles: across corners 0 and 2, unless
/// that turns one against `normal`, the quad's own, and across 1 and 3 turns them less so.
fn cut(corners: [Vec3; 4], normal: Vec3) -> [u32; 6] {
    let [a, b, c, d] = corners;
    let across_02 = [cross(sub(b, a), sub(c, a)), cross(sub(c, a), sub(d, a))];
    if across_02.iter().all(|&face| dot(face, normal) >= 0.0) {
        return SPLITS[0];
    }
    let across_13 = [cross(sub(c, b), sub(d, b)), cross(sub(d, b), sub(a, b))];
    if least_agreement(across_13, normal) > least_agreement(across_02, normal) {
        SPLITS[1]
    } else {
        SPLITS[0]
    }
}

/// The lesser cosine between either face's normal and `normal`; a face with no area agrees.
fn least_agreement(faces: [Vec3; 2], normal: Vec3) -> f64 {
    let agreement = |face: Vec3| normalised(face).map_or(1.0, |unit| dot(unit, normal));
    let [one, two] = faces;
    agreement(one).min(agreement(two))
}

#[cfg(test)]
#[path = "surface.tests.rs"]
mod tests;
