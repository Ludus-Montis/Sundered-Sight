//! Spec 0006, 3a.6: what M1's checks don't see of a region's mesh, its normals.
use bevy::mesh::{Mesh, VertexAttributeValues};
use form::{Look, RegionIndex, SampledVolume, VolumeSample};
use quantities::spatial::SurfaceDistance;

use super::*;

/// Region (0, 0, 0) seen as an earthy floor with its top at 1.1 m.
fn floor() -> SampledVolume {
    let mut samples = Vec::new();
    for _x in 0..20 {
        for _y in 0..20 {
            for k in 0..20_u32 {
                let z = -0.5 + f64::from(k) * 0.25;
                let distance = SurfaceDistance::from_metres(z - 1.1).expect("finite");
                samples.push(VolumeSample {
                    distance,
                    look: distance.is_solid().then_some(Look::Earthy),
                });
            }
        }
    }
    SampledVolume::new(RegionIndex { x: 0, y: 0, z: 0 }, samples).expect("every sample")
}

#[test]
fn a_floors_normals_point_up_bevys_y() {
    let mesh = terrain_mesh(&floor());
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

#[test]
fn the_worlds_axes_turn_into_bevys() {
    assert_eq!(bevy_axes([1.0, 2.0, 3.0]), [1.0, 3.0, -2.0]);
}
