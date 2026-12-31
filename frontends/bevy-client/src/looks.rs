//! What a region's drawn faces look like (spec 0130, 3b.3a): the palette entry of each quad of
//! its mesh, so a ping on an untouched surface can read what was made out there. Read from the
//! place belief the session sent, never the world.

use bevy::prelude::Component;
use form::{EntryIndex, Feature, Palette, SampledVolume};
use surface::Surface;

/// A region's palette, and the entry of each quad of its mesh, in the mesh's order: two
/// triangles a quad.
#[derive(Component, Debug, Clone)]
pub struct Looks {
    palette: Palette,
    quads: Vec<EntryIndex>,
}

impl Looks {
    /// The looks of `volume`'s region, as its mesh is drawn.
    ///
    /// Cost: meshes the region, as [`crate::terrain_mesh`] does; the client takes both from one
    /// surface when it draws, so this is for whoever has only a volume.
    pub fn of(volume: &SampledVolume) -> Looks {
        Looks::from_quads(volume, Surface::of(volume).into_parts().entries)
    }

    /// The looks of `volume`'s quads drawn from `quads`' entries of its palette, in order.
    pub(crate) fn from_quads(volume: &SampledVolume, quads: Vec<EntryIndex>) -> Looks {
        Looks {
            palette: volume.palette().clone(),
            quads,
        }
    }

    /// What was made out where triangle `triangle` of the mesh was drawn: its quad's palette
    /// entry. Empty past the mesh's end, or for nothing made out.
    pub fn at(&self, triangle: usize) -> &[Feature] {
        self.quads
            .get(triangle / 2)
            .and_then(|&entry| self.palette.features(entry))
            .unwrap_or(&[])
    }
}
