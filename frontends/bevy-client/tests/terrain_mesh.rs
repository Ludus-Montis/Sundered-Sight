//! Spec 0006, 3a.6 M1: the mesh is the terrain's surface (`specs/0006-the-split.md`).
//!
//! The same file on both branches of the mesher spike. Each region's Bevy mesh is turned
//! back into world-space triangles and checked with `mesh-cases`.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy_client::terrain_mesh;
use form::Look;
use mesh_cases::{
    Case, Triangle, doubled_triangles, farthest_from_surface, nearest_corner, open_edges,
    wrong_looks,
};
use quantities::spatial::{WorldCoordinate, WorldPosition};

const MESHED: [Case; 3] = [Case::Room, Case::Hills, Case::Gyroid];

fn world(x: f32, y: f32, z: f32) -> WorldPosition {
    let c = |m: f32| WorldCoordinate::from_metres(f64::from(m)).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

/// The look a vertex's linear colour names: soil's sRGB (0.62, 0.42, 0.24) and rock's
/// (0.78, 0.78, 0.74), each as linear light.
fn look_of([red, green, blue, _]: [f32; 4]) -> Look {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    if near(red, 0.3424) && near(green, 0.1473) && near(blue, 0.0470) {
        Look::Earthy
    } else if near(red, 0.5705) && near(green, 0.5705) && near(blue, 0.5071) {
        Look::Stony
    } else {
        panic!("{red}, {green}, {blue} is no look's colour")
    }
}

/// A mesh's triangles in world axes: Bevy's (x, y, z) is the world's (x, -z, y).
fn triangles_of(mesh: &Mesh) -> Vec<Triangle> {
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return Vec::new();
    };
    if positions.is_empty() {
        return Vec::new();
    }
    let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
    else {
        panic!("a mesh with positions has colours");
    };
    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("a mesh with positions has u32 indices");
    };
    let corner = |i: u32| {
        let [x, y, z] = positions[i as usize];
        world(x, -z, y)
    };
    indices
        .chunks_exact(3)
        .map(|t| Triangle {
            corners: [corner(t[0]), corner(t[1]), corner(t[2])],
            look: look_of(colours[t[0] as usize]),
        })
        .collect()
}

fn triangles(case: Case) -> Vec<Triangle> {
    case.regions()
        .iter()
        .flat_map(|volume| triangles_of(&terrain_mesh(volume)))
        .collect()
}

#[test]
fn every_case_is_closed() {
    for case in MESHED {
        let mesh = triangles(case);
        assert!(!mesh.is_empty(), "{} has a surface", case.name());
        assert_eq!(open_edges(&mesh), 0, "{} is closed", case.name());
    }
}

#[test]
fn no_triangle_is_drawn_twice() {
    for case in MESHED {
        assert_eq!(doubled_triangles(&triangles(case)), 0, "{}", case.name());
    }
}

#[test]
fn every_face_lies_on_the_surface() {
    for case in MESHED {
        let farthest = farthest_from_surface(case, &triangles(case)).expect("triangles");
        assert!(
            farthest.metres() <= 0.125,
            "{}: {} m off",
            case.name(),
            farthest.metres()
        );
    }
}

#[test]
fn every_face_looks_like_what_is_behind_it() {
    for case in MESHED {
        let mesh = triangles(case);
        let wrong = wrong_looks(case, &mesh);
        assert!(
            wrong * 100 <= mesh.len(),
            "{}: {wrong} of {}",
            case.name(),
            mesh.len()
        );
    }
}

#[test]
fn the_rooms_sharp_corners_are_kept() {
    let mesh = triangles(Case::Room);
    for corner in Case::Room.sharp_corners() {
        let near = nearest_corner(&mesh, corner).expect("triangles");
        assert!(
            near.metres() <= 0.01,
            "{corner:?}: nearest vertex {} m away",
            near.metres()
        );
    }
}

#[test]
fn a_region_without_a_surface_draws_nothing() {
    for case in [Case::Air, Case::Solid] {
        assert!(triangles(case).is_empty(), "{}", case.name());
    }
}
