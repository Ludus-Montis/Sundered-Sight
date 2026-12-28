//! A region's terrain as a Bevy mesh (spec 0006, 3a.6 spike C): the `surface` crate meshes
//! it, and this copies the result into Bevy's buffers.
//!
//! Cost a region: the points' and normals' buffers are moved, and turned into Bevy's axes
//! in place (same size and alignment, so `collect` reuses them); the indices are moved. The
//! colours are the one buffer allocated here, 16 bytes a vertex.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use form::{Look, SampledVolume};
use surface::{Surface, SurfaceParts};

use crate::tiles::look_colour;

/// The whole surface of `volume`'s region (Decision 0117-1): `POSITION` in Bevy's axes
/// (world x, z, -y; Y up) in metres; `NORMAL`, each face's own; `COLOR`, the look's colour,
/// linear; four vertices a quad, their own, and `u32` indices, two triangles a quad. A
/// region with no surface gives a mesh with no vertices.
pub fn terrain_mesh(volume: &SampledVolume) -> Mesh {
    let SurfaceParts {
        points,
        normals,
        looks,
        indices,
    } = Surface::of(volume).into_parts();
    let positions: Vec<[f32; 3]> = points.into_iter().map(|p| bevy_axes(p.metres())).collect();
    let normals: Vec<[f32; 3]> = normals
        .into_iter()
        .map(|n| bevy_axes(n.components()))
        .collect();
    let mut colours = Vec::with_capacity(positions.len());
    for &look in &looks {
        colours.extend([vertex_colour(look); 4]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_indices(Indices::U32(indices))
}

/// The world's (x, y, z), Z up, in Bevy's axes, Y up: (x, z, -y). A rotation, so a face's
/// winding, and which side is its front, are kept.
fn bevy_axes([x, y, z]: [f32; 3]) -> [f32; 3] {
    [x, z, -y]
}

/// A look's colour as a vertex's linear RGBA, opaque.
fn vertex_colour(look: Look) -> [f32; 4] {
    let colour = look_colour(look);
    [colour.red, colour.green, colour.blue, 1.0]
}

#[cfg(test)]
#[path = "terrain_mesh.tests.rs"]
mod tests;
