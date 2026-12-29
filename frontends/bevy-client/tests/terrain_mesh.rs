//! Spec 0006, 3a.6 M1: the mesh is the terrain's surface (`specs/0006-the-split.md`); spec 0130
//! (3b.1) R12: each face is drawn in the colour its region's palette gives it.
//!
//! Each region's Bevy mesh is turned back into world-space triangles, each with the content
//! colour its vertices' linear colour names, and checked with `mesh-cases`.
//!
//! Spec 0130, 3b.3a R17: a region's looks give the palette entry of each triangle of its
//! mesh, in the mesh's order, for the ping to read.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy_client::{Looks, terrain_mesh};
use form::PerceivedColour;
use mesh_cases::{
    Case, EARTH, STONE, Triangle, doubled_triangles, farthest_from_surface, nearest_corner,
    open_edges, wrong_colours,
};
use quantities::spatial::{WorldCoordinate, WorldPosition};

const MESHED: [Case; 3] = [Case::Room, Case::Hills, Case::Gyroid];

fn world(x: f32, y: f32, z: f32) -> WorldPosition {
    let c = |m: f32| WorldCoordinate::from_metres(f64::from(m)).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

/// The content colour a vertex's linear colour names: earth or grey stone, as the client draws
/// them, through `PerceivedColour::linear_rgb`.
fn colour_of([red, green, blue, alpha]: [f32; 4]) -> PerceivedColour {
    let near = |a: [f32; 3]| {
        [red, green, blue]
            .iter()
            .zip(a)
            .all(|(found, expected)| (found - expected).abs() < 1e-3)
    };
    assert!((alpha - 1.0).abs() < 1e-6, "opaque");
    [EARTH, STONE]
        .map(PerceivedColour::from_srgb)
        .into_iter()
        .find(|colour| near(colour.linear_rgb()))
        .unwrap_or_else(|| panic!("{red}, {green}, {blue} is no content colour"))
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
            colour: colour_of(colours[t[0] as usize]),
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
fn every_face_is_drawn_in_the_colour_behind_it() {
    for case in MESHED {
        let mesh = triangles(case);
        let wrong = wrong_colours(case, &mesh);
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

// Spec 0130, 3b.3a R17: the looks follow the mesh, triangle by triangle.

#[test]
fn looks_follow_the_mesh() {
    for case in MESHED {
        for volume in case.regions() {
            let drawn = triangles_of(&terrain_mesh(&volume));
            let looks = Looks::of(&volume);
            for (index, triangle) in drawn.iter().enumerate() {
                let features: &[form::Feature] = looks.at(index);
                let colour = features.iter().find_map(|&feature| {
                    if let form::Feature::Colour(colour) = feature {
                        Some(colour)
                    } else {
                        None
                    }
                });
                assert_eq!(
                    colour,
                    Some(triangle.colour),
                    "{case:?}: triangle {index} looks as it is drawn"
                );
            }
            assert_eq!(
                looks.at(drawn.len()),
                &[] as &[form::Feature],
                "{case:?}: nothing past the mesh's end"
            );
        }
    }
}
