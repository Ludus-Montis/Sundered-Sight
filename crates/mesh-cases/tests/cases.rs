//! Spec 0006, 3a.6 settled point 5: the benchmark terrain every mesher on trial is measured
//! and checked against (`specs/0006-the-split.md`).
//!
//! Written before the implementation. A case is a set of regions' sampled volumes, sampled
//! as the world does it: distances at each sample point, air clamped at one spacing, fills
//! combined by the nearer surface and the last fill's colour, each solid sample seen in its
//! colour through its region's palette (spec 0130, 3b.1 R12). The checks take a mesh as plain
//! triangles in world metres, each drawn in a colour, so any mesher can be checked the same
//! way.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{Feature, PerceivedColour, RegionIndex, SampledVolume, VolumeSample};
use mesh_cases::{
    Case, EARTH, STONE, Triangle, doubled_triangles, farthest_from_surface, nearest_corner,
    open_edges, wrong_colours,
};
use quantities::spatial::{WorldCoordinate, WorldPosition};

const TOLERANCE: f64 = 1e-9;

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let c = |m| WorldCoordinate::from_metres(m).expect("test value is a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

fn earth() -> PerceivedColour {
    PerceivedColour::from_srgb(EARTH)
}

fn stone() -> PerceivedColour {
    PerceivedColour::from_srgb(STONE)
}

fn triangle(corners: [(f64, f64, f64); 3], colour: PerceivedColour) -> Triangle {
    Triangle {
        corners: corners.map(|(x, y, z)| at(x, y, z)),
        colour,
    }
}

/// The colour `volume`'s palette says `sample` was seen in, if any.
fn colour_of(volume: &SampledVolume, sample: VolumeSample) -> Option<PerceivedColour> {
    let features = volume.palette().features(sample.entry)?;
    features.iter().find_map(|feature| match feature {
        Feature::Colour(colour) => Some(*colour),
        Feature::Hardness(_)
        | Feature::Roughness(_)
        | Feature::Coarseness(_)
        | Feature::Slipperiness(_) => None,
    })
}

/// A closed tetrahedron, its faces all `colour`.
fn tetrahedron(colour: PerceivedColour) -> Vec<Triangle> {
    let (a, b, c, d) = (
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.0, 1.0, 0.0),
        (0.0, 0.0, 1.0),
    );
    [[a, c, b], [a, b, d], [a, d, c], [b, c, d]]
        .into_iter()
        .map(|corners| triangle(corners, colour))
        .collect()
}

fn region(x: i64, y: i64, z: i64) -> RegionIndex {
    RegionIndex { x, y, z }
}

#[test]
fn every_case_has_a_name_and_regions() {
    let names: Vec<&str> = Case::ALL.iter().map(|case| case.name()).collect();
    assert_eq!(names, ["room", "hills", "gyroid", "air", "solid"]);
    for case in Case::ALL {
        assert!(!case.regions().is_empty(), "{} has regions", case.name());
    }
}

#[test]
fn the_room_is_seen_in_the_regions_sight_sends_for_it() {
    // Spec 0003's room, its extent grown by one sample on its low side, as sight does it.
    let regions: Vec<RegionIndex> = Case::Room
        .regions()
        .iter()
        .map(form::SampledVolume::region)
        .collect();
    assert_eq!(regions.len(), 32);
    assert_eq!(regions.first(), Some(&region(-1, -1, -1)));
    assert_eq!(regions.last(), Some(&region(2, 2, 0)));
}

#[test]
fn a_case_is_sampled_as_the_world_samples_it() {
    let room = Case::Room.regions();
    let volume = room
        .iter()
        .find(|v| v.region() == region(0, 0, 0))
        .expect("the room covers region (0, 0, 0)");
    let sample = |x, y, z| volume.sample_at(at(x, y, z)).expect("a sample point");

    let floor = sample(2.5, 2.5, -0.25);
    assert!(
        (floor.distance.metres() + 0.25).abs() < TOLERANCE,
        "0.25 m into the floor"
    );
    assert_eq!(colour_of(volume, floor), Some(earth()));
    let air = sample(2.5, 2.5, 1.0);
    assert!(
        (air.distance.metres() - 0.25).abs() < TOLERANCE,
        "air clamped at one spacing"
    );
    assert_eq!(colour_of(volume, air), None);
    assert_eq!(
        colour_of(volume, sample(0.5, 2.5, 1.0)),
        Some(stone()),
        "the west wall"
    );
    assert_eq!(
        colour_of(volume, sample(2.5, 2.5, 0.0)),
        Some(earth()),
        "the floor's top is solid"
    );
}

#[test]
fn the_empty_cases_are_all_air_or_all_solid() {
    for (case, solid) in [(Case::Air, false), (Case::Solid, true)] {
        for volume in case.regions() {
            let probe = volume
                .sample_at(at(1.0, 1.0, 1.0))
                .expect("region (0, 0, 0) holds (1, 1, 1)");
            assert_eq!(probe.distance.is_solid(), solid, "{}", case.name());
        }
    }
}

#[test]
fn the_gyroid_crosses_almost_every_cell() {
    // The worst case: a surface through most cells of every region it covers.
    let gyroid = Case::Gyroid.regions();
    assert_eq!(gyroid.len(), 8);
    let volume = gyroid.first().expect("a region");
    let mut solid = 0;
    let mut air = 0;
    for i in 0..16 {
        let x = f64::from(i) * 0.25;
        let sample = volume.sample_at(at(x, 1.0, 1.0)).expect("a sample point");
        if sample.distance.is_solid() {
            solid += 1;
        } else {
            air += 1;
        }
    }
    assert!(
        solid >= 4 && air >= 4,
        "{solid} solid, {air} air along a row"
    );
}

#[test]
fn a_closed_mesh_has_no_open_edges_and_a_lone_triangle_has_three() {
    assert_eq!(open_edges(&tetrahedron(stone())), 0);
    let lone = [triangle(
        [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)],
        stone(),
    )];
    assert_eq!(open_edges(&lone), 3);
}

#[test]
fn a_triangle_drawn_twice_is_counted_whatever_its_order() {
    let mut mesh = tetrahedron(stone());
    assert_eq!(doubled_triangles(&mesh), 0);
    mesh.push(triangle(
        [(1.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 1.0)],
        stone(),
    ));
    assert_eq!(doubled_triangles(&mesh), 1);
}

#[test]
fn a_triangle_off_the_surface_is_measured_from_it() {
    // A triangle on the room's floor, and one hovering 0.1 m above it.
    let on = triangle([(2.0, 2.0, 0.0), (3.0, 2.0, 0.0), (2.0, 3.0, 0.0)], earth());
    let above = triangle([(2.0, 2.0, 0.1), (3.0, 2.0, 0.1), (2.0, 3.0, 0.1)], earth());
    let farthest = |mesh: &[Triangle]| {
        farthest_from_surface(Case::Room, mesh)
            .expect("a mesh with triangles")
            .metres()
    };
    assert!(farthest(std::slice::from_ref(&on)) < TOLERANCE);
    assert!((farthest(&[on, above]) - 0.1).abs() < 1e-6);
    assert_eq!(farthest_from_surface(Case::Room, &[]), None);
}

#[test]
fn a_face_must_be_drawn_in_the_colour_of_the_solid_beneath_it() {
    let floor = |colour| triangle([(2.0, 2.0, 0.0), (3.0, 2.0, 0.0), (2.0, 3.0, 0.0)], colour);
    assert_eq!(wrong_colours(Case::Room, &[floor(earth())]), 0);
    assert_eq!(wrong_colours(Case::Room, &[floor(stone())]), 1);
}

#[test]
fn a_face_across_two_colours_may_take_either() {
    // On the room's outer west face, the earth floor (below z = 0) meets the stone wall
    // (above it) exactly at z = 0, so a face spanning the junction can rightly be either.
    let across = |colour| {
        triangle(
            [(0.0, 2.0, -0.125), (0.0, 2.25, -0.125), (0.0, 2.25, 0.125)],
            colour,
        )
    };
    assert_eq!(wrong_colours(Case::Room, &[across(stone())]), 0);
    assert_eq!(wrong_colours(Case::Room, &[across(earth())]), 0);
}

#[test]
fn the_room_names_its_sharp_corners_and_a_mesh_is_measured_to_them() {
    let corners = Case::Room.sharp_corners();
    assert!(
        corners.contains(&at(6.0, 4.0, 0.5)),
        "the lower step's corner"
    );
    assert!(
        corners.contains(&at(7.0, 2.0, 1.0)),
        "the upper step's corner"
    );
    assert!(corners.contains(&at(2.0, 5.0, 0.25)), "the bed's corner");
    assert!(
        Case::Gyroid.sharp_corners().is_empty(),
        "a smooth case has none"
    );

    let mesh = tetrahedron(stone());
    let near = |x, y, z| {
        nearest_corner(&mesh, at(x, y, z))
            .expect("a mesh with corners")
            .metres()
    };
    assert!(near(1.0, 0.0, 0.0) < TOLERANCE);
    assert!((near(2.0, 0.0, 0.0) - 1.0).abs() < TOLERANCE);
}
