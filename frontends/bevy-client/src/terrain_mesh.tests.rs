//! Spec 0006, 3a.6: what M1's checks don't see of a region's mesh, its normals; spec 0130
//! (3b.1) R12: its colours, from the region's palette, and the magenta fallback for a face
//! seen as nothing made out (settled point 9).
use bevy::mesh::{Mesh, VertexAttributeValues};
use form::{
    EntryIndex, Feature, Palette, PerceivedColour, RegionIndex, SampledVolume, VolumeSample,
};
use quantities::spatial::SurfaceDistance;

use super::*;
use crate::pattern::LookValues;

/// Earth, as the content's soil looks: sRGB.
const EARTH: [u8; 3] = [0x9e, 0x6b, 0x3d];

/// Region (0, 0, 0) seen as an earth floor with its top at 1.1 m.
fn floor() -> SampledVolume {
    let mut palette = Palette::new();
    let earth = Feature::Colour(PerceivedColour::from_srgb(EARTH));
    let earth_entry = palette.entry_for(&[earth]).expect("room left");
    floor_seen_as(earth_entry, palette)
}

/// Region (0, 0, 0), a floor with its top at 1.1 m, its solid seen as `solid` in `palette`.
fn floor_seen_as(solid: EntryIndex, palette: Palette) -> SampledVolume {
    let mut samples = Vec::new();
    for _x in 0..20 {
        for _y in 0..20 {
            for k in 0..20_u32 {
                let z = -0.5 + f64::from(k) * 0.25;
                let distance = SurfaceDistance::from_metres(z - 1.1).expect("finite");
                let entry = if distance.is_solid() {
                    solid
                } else {
                    EntryIndex::NOTHING
                };
                samples.push(VolumeSample { distance, entry });
            }
        }
    }
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, samples, palette).expect("every sample")
}

#[test]
fn a_floors_normals_point_up_bevys_y() {
    let mesh = terrain_mesh(&floor(), &mut LookValues::default());
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        panic!("a mesh has normals");
    };
    assert_eq!(normals.len(), 4 * 16 * 16);
    for &[x, y, z] in normals {
        assert!(
            x.abs() < 1e-6 && (y - 1.0).abs() < 1e-6 && z.abs() < 1e-6,
            "{x}, {y}, {z}"
        );
    }
}

/// Every vertex colour of `mesh`.
fn colours(mesh: &Mesh) -> Vec<[f32; 4]> {
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("a mesh has colours");
    };
    colours.clone()
}

fn near(found: [f32; 4], expected: [f32; 4]) -> bool {
    found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-4)
}

#[test]
fn a_face_takes_its_palettes_colour() {
    let [red, green, blue] = PerceivedColour::from_srgb(EARTH).linear_rgb();
    let found = colours(&terrain_mesh(&floor(), &mut LookValues::default()));

    assert_eq!(found.len(), 4 * 16 * 16);
    assert!(
        found.iter().all(|&c| near(c, [red, green, blue, 1.0])),
        "earth, as linear light"
    );
}

#[test]
fn a_face_seen_as_nothing_takes_the_magenta_fallback() {
    // A solid floor seen, but with nothing made out: loud, so it can't pass for content.
    let found = colours(&terrain_mesh(
        &floor_seen_as(EntryIndex::NOTHING, Palette::new()),
        &mut LookValues::default(),
    ));

    assert_eq!(found.len(), 4 * 16 * 16);
    assert!(
        found.iter().all(|&c| near(c, [1.0, 0.0, 1.0, 1.0])),
        "magenta: {:?}",
        found.first()
    );
}
