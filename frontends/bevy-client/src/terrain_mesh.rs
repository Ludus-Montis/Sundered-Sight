//! A region's terrain as a Bevy mesh (spec 0006, 3a.6 spike C): the `surface` crate meshes
//! it, and this copies the result into Bevy's buffers.
//!
//! Cost a region: the points' and normals' buffers are moved, and turned into Bevy's axes
//! in place (same size and alignment, so `collect` reuses them); the indices are moved. The
//! colours are the one buffer allocated here, 16 bytes a vertex, each palette entry's colour
//! worked out once.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use form::SampledVolume;
use surface::{Surface, SurfaceParts};

use crate::{axes::bevy_axes, face_colours::FaceColours, looks::Looks};

/// The whole surface of `volume`'s region (Decision 0117-1): `POSITION` in Bevy's axes
/// (world x, z, -y; Y up) in metres; `NORMAL`, each face's own; `COLOR`, the colour the
/// region's palette gives the face, linear, or magenta for nothing made out (spec 0130); four
/// vertices a quad, their own, and `u32` indices, two triangles a quad. A region with no
/// surface gives a mesh with no vertices.
pub fn terrain_mesh(volume: &SampledVolume) -> Mesh {
    drawn(volume).0
}

/// `volume`'s region drawn: its mesh, as [`terrain_mesh`] says, and its looks, the palette
/// entry of each quad (spec 0130, 3b.3a), from one meshing of the region. The quads' entries
/// are copied for the looks, two bytes a quad.
pub(crate) fn drawn(volume: &SampledVolume) -> (Mesh, Looks) {
    let SurfaceParts {
        points,
        normals,
        seen,
        indices,
    } = Surface::of(volume).into_parts();
    let positions: Vec<[f32; 3]> = points.into_iter().map(|p| bevy_axes(p.metres())).collect();
    let normals: Vec<[f32; 3]> = normals
        .into_iter()
        .map(|n| bevy_axes(n.components()))
        .collect();
    let mut faces = FaceColours::of(volume.palette());
    let mut colours = Vec::with_capacity(positions.len());
    for &entry in &seen {
        colours.extend([faces.colour(entry); 4]);
    }
    let looks = Looks::from_quads(volume.palette().clone(), seen);
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices));
    (mesh, looks)
}

#[cfg(test)]
#[path = "terrain_mesh.tests.rs"]
mod tests;
