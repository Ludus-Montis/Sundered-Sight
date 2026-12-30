//! What a region's drawn faces look like, and where each is (spec 0130, 3b.3a and 3b.3c): the
//! palette entry and the centre of each quad of its mesh, so a ping on an untouched surface can
//! read what was made out there, and each face can be drawn by the reading at its centre. Read
//! from the place belief the session sent, never the world.

use bevy::prelude::Component;
use form::{Feature, Palette, RegionIndex, SampledVolume, SeenIndex};
use quantities::spatial::{WorldCoordinate, WorldPosition};
use surface::{Surface, SurfacePoint};

/// A region's palette, and the entry and centre of each quad of its mesh, in the mesh's order:
/// two triangles a quad.
#[derive(Component, Debug, Clone)]
pub struct Looks {
    region: RegionIndex,
    palette: Palette,
    quads: Vec<SeenIndex>,
    centres: Vec<WorldPosition>,
}

impl Looks {
    /// The looks of `volume`'s region, as its mesh is drawn.
    ///
    /// Cost: meshes the region, as [`crate::terrain_mesh`] does; the client takes both from one
    /// surface when it draws, so this is for whoever has only a volume.
    pub fn of(volume: &SampledVolume) -> Looks {
        let parts = Surface::of(volume).into_parts();
        Looks::from_quads(volume, parts.seen, &parts.points)
    }

    /// The looks of `volume`'s quads drawn from `quads`' entries of its palette, at `points`,
    /// four corners a quad, in order.
    ///
    /// Cost: one centre a quad, 24 bytes each, kept beside its 2-byte entry.
    pub(crate) fn from_quads(
        volume: &SampledVolume,
        quads: Vec<SeenIndex>,
        points: &[SurfacePoint],
    ) -> Looks {
        let (quads_of_points, _) = points.as_chunks::<4>();
        let centres = quads_of_points
            .iter()
            .filter_map(|corners| centre_of(corners))
            .collect();
        Looks {
            region: volume.region(),
            palette: volume.palette().clone(),
            quads,
            centres,
        }
    }

    /// Which region it is.
    pub fn region(&self) -> RegionIndex {
        self.region
    }

    /// What was made out where triangle `triangle` of the mesh was drawn: its quad's palette
    /// entry. Empty past the mesh's end, or for nothing made out.
    pub fn at(&self, triangle: usize) -> &[Feature] {
        self.quads
            .get(triangle / 2)
            .and_then(|&seen| self.palette.features(seen))
            .unwrap_or(&[])
    }

    /// Where quad `quad` of the mesh is: the mean of its corners. `None` past the mesh's end.
    pub fn centre(&self, quad: usize) -> Option<WorldPosition> {
        self.centres.get(quad).copied()
    }

    /// Whether any quad was drawn from an entry holding exactly `look`.
    pub fn holds(&self, look: &[Feature]) -> bool {
        self.palette.entries().any(|entry| entry == look)
    }
}

/// The mean of a quad's corners, in world space; `None` outside the world, which a surface
/// never is.
fn centre_of(corners: &[SurfacePoint]) -> Option<WorldPosition> {
    let mean = |axis: usize| {
        let sum: f64 = corners
            .iter()
            .map(|corner| f64::from(corner.metres()[axis]))
            .sum();
        WorldCoordinate::from_metres(sum / 4.0).ok()
    };
    Some(WorldPosition::new(mean(0)?, mean(1)?, mean(2)?))
}
