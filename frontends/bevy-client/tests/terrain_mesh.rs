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

// Spec 0130, 3b.3c R29: the mesh carries each face's look, its four values in the two UV
// channels: UV_0 roughness and coarseness, UV_1 slipperiness and hardness, each the middle of
// its bands; a property the look lacks is 0.5.

/// Region (0, 0, 0), solid below z = 0.875 m, made out as `look`.
fn floor(look: &[form::Feature]) -> form::SampledVolume {
    let mut palette = form::Palette::new();
    let seen = palette.entry_for(look).expect("room in the palette");
    let distance = |m| quantities::spatial::SurfaceDistance::from_metres(m).expect("finite");
    let mut samples = Vec::new();
    for _ in 0..20 {
        for _ in 0..20 {
            for k in 0..20_u32 {
                let z = -0.5 + 0.25 * f64::from(k);
                samples.push(form::VolumeSample {
                    distance: distance(z - 0.875),
                    seen,
                });
            }
        }
    }
    let region = form::RegionIndex { x: 0, y: 0, z: 0 };
    form::SampledVolume::new(region, samples, palette).expect("every sample")
}

/// Bands `from` up to `to` of 4.
fn of_four(from: u16, to: u16) -> form::Bands {
    let four = std::num::NonZeroU16::new(4).expect("not zero");
    form::Bands::new(from, to, four).expect("within 4")
}

/// The mesh's values in UV channel `channel`, one per vertex.
fn uvs(mesh: &Mesh, channel: bevy::mesh::MeshVertexAttribute) -> Vec<[f32; 2]> {
    let Some(VertexAttributeValues::Float32x2(values)) = mesh.attribute(channel) else {
        panic!("the mesh carries UV values");
    };
    values.clone()
}

#[test]
fn a_mesh_carries_each_faces_look() {
    use form::Feature::{Coarseness, Colour, Hardness, Roughness, Slipperiness};
    let grey = Colour(PerceivedColour::from_srgb(STONE));
    let look = [
        grey,
        Hardness(of_four(2, 3)),
        Roughness(of_four(2, 3)),
        Coarseness(of_four(1, 2)),
        Slipperiness(of_four(0, 1)),
    ];

    let mesh = terrain_mesh(&floor(&look));
    let (first, second) = (
        uvs(&mesh, Mesh::ATTRIBUTE_UV_0),
        uvs(&mesh, Mesh::ATTRIBUTE_UV_1),
    );
    assert!(!first.is_empty(), "the floor has a surface");
    assert!(
        first.iter().all(|&uv| uv == [0.625, 0.375]),
        "roughness, coarseness"
    );
    assert!(
        second.iter().all(|&uv| uv == [0.125, 0.625]),
        "slipperiness, hardness"
    );

    let colour_only = terrain_mesh(&floor(&[grey]));
    assert!(
        uvs(&colour_only, Mesh::ATTRIBUTE_UV_0)
            .iter()
            .chain(&uvs(&colour_only, Mesh::ATTRIBUTE_UV_1))
            .all(|&uv| uv == [0.5, 0.5]),
        "what a look lacks is drawn at the middle"
    );
}

#[test]
fn looks_give_each_quads_centre() {
    let grey = form::Feature::Colour(PerceivedColour::from_srgb(STONE));
    let volume = floor(&[grey]);
    let mesh = terrain_mesh(&volume);
    let looks = Looks::of(&volume);
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("the floor has positions");
    };

    let quads = positions.len() / 4;
    for (quad, corners) in positions.chunks_exact(4).enumerate() {
        let mean = |axis: usize| corners.iter().map(|c| c[axis]).sum::<f32>() / 4.0;
        let expected = world(mean(0), -mean(2), mean(1));
        let centre = looks.centre(quad).expect("a quad's centre");
        assert!(
            centre.distance_to(expected).metres() < 1e-4,
            "quad {quad}: {centre:?}, not {expected:?}"
        );
    }
    assert_eq!(looks.centre(quads), None, "nothing past the mesh's end");
}
