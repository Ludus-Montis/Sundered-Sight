//! Spec 0006, 3a.6 M1, spike C: a region's surface, from its sampled volume alone
//! (`specs/0006-the-split.md`; Decision 0117-1).
//!
//! Written before the implementation, against the public API only. M1's six checks are the
//! client's, with the same names and thresholds: each region's `Surface` is turned into
//! world-space triangles and checked with `mesh-cases`. The rest pin the layout the client
//! copies into its mesh.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use form::{Look, RegionIndex, SampledVolume, VolumeSample};
use mesh_cases::{
    Case, Triangle, doubled_triangles, farthest_from_surface, nearest_corner, open_edges,
    wrong_looks,
};
use quantities::spatial::{SurfaceDistance, WorldCoordinate, WorldPosition};
use surface::{Surface, SurfaceParts};

const MESHED: [Case; 3] = [Case::Room, Case::Hills, Case::Gyroid];

fn world([x, y, z]: [f32; 3]) -> WorldPosition {
    let c = |m: f32| WorldCoordinate::from_metres(f64::from(m)).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

/// A surface's triangles, from its indices: each takes the look of its quad.
fn triangles_of(surface: &Surface) -> Vec<Triangle> {
    let corner = |i: u32| world(surface.points()[i as usize].metres());
    surface
        .indices()
        .chunks_exact(3)
        .map(|t| Triangle {
            corners: [corner(t[0]), corner(t[1]), corner(t[2])],
            look: surface.looks()[t[0] as usize / 4],
        })
        .collect()
}

fn triangles(case: Case) -> Vec<Triangle> {
    case.regions()
        .iter()
        .flat_map(|volume| triangles_of(&Surface::of(volume)))
        .collect()
}

/// Region (0, 0, 0), solid where `solid` says, earthy, its distance `z - top` or `top - z`.
fn flat(top: f64, solid_below: bool) -> SampledVolume {
    let region = RegionIndex { x: 0, y: 0, z: 0 };
    let min = region.sampled_bounds().expect("in the world").min();
    let mut samples = Vec::new();
    for _ in 0..20 {
        for _ in 0..20 {
            for k in 0..20_u32 {
                let z = min.z.metres() + f64::from(k) * 0.25;
                let d = if solid_below { z - top } else { top - z };
                let distance = SurfaceDistance::from_metres(d).expect("finite");
                let look = distance.is_solid().then_some(Look::Earthy);
                samples.push(VolumeSample { distance, look });
            }
        }
    }
    SampledVolume::new(region, samples).expect("every sample")
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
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
        for volume in case.regions() {
            let surface = Surface::of(&volume);
            assert!(surface.points().is_empty(), "{}", case.name());
            assert!(surface.indices().is_empty(), "{}", case.name());
        }
    }
}

#[test]
fn each_quad_has_four_points_four_normals_one_look_and_two_triangles() {
    for case in MESHED {
        for volume in case.regions() {
            let surface = Surface::of(&volume);
            let quads = surface.looks().len();
            assert_eq!(surface.points().len(), 4 * quads, "{}", case.name());
            assert_eq!(surface.normals().len(), 4 * quads, "{}", case.name());
            let expected: Vec<u32> = (0..u32::try_from(quads).expect("few quads"))
                .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| 4 * q + i))
                .collect();
            assert_eq!(surface.indices(), expected, "{}", case.name());
        }
    }
}

#[test]
fn a_surfaces_parts_are_what_it_shows() {
    let volume = Case::Room.regions().into_iter().next().expect("a region");
    let surface = Surface::of(&volume);
    let (points, normals, looks) = (
        surface.points().to_vec(),
        surface.normals().to_vec(),
        surface.looks().to_vec(),
    );
    assert!(!looks.is_empty(), "the room's first region has a surface");
    let SurfaceParts {
        points: p,
        normals: n,
        looks: l,
    } = surface.into_parts();
    assert_eq!((p, n, l), (points, normals, looks));
}

#[test]
fn every_normal_is_its_faces_own_and_agrees_with_its_triangles() {
    for case in MESHED {
        for volume in case.regions() {
            let surface = Surface::of(&volume);
            let points = surface.points().chunks_exact(4);
            for (quad, normals) in points.zip(surface.normals().chunks_exact(4)) {
                let normal = normals[0].components();
                assert!(normals.iter().all(|n| n.components() == normal), "flat");
                assert!((dot(normal, normal) - 1.0).abs() < 1e-4, "unit: {normal:?}");
                let [a, b, c, d] = [0, 1, 2, 3].map(|i| quad[i].metres());
                for [u, v, w] in [[a, b, c], [a, c, d]] {
                    let facing = cross(sub(v, u), sub(w, u));
                    assert!(dot(facing, normal) >= 0.0, "{}: {normal:?}", case.name());
                }
            }
        }
    }
}

#[test]
fn a_floor_faces_up_and_a_ceiling_faces_down() {
    for (solid_below, up) in [(true, 1.0), (false, -1.0)] {
        let surface = Surface::of(&flat(1.1, solid_below));
        assert_eq!(surface.looks().len(), 16 * 16, "one quad per own column");
        for normal in surface.normals() {
            let [x, y, z] = normal.components();
            assert!(x.abs() < 1e-6 && y.abs() < 1e-6, "{normal:?}");
            assert!((z - up).abs() < 1e-6, "{normal:?}");
        }
        for point in surface.points() {
            assert!((point.metres()[2] - 1.1).abs() < 1e-5, "{point:?}");
        }
    }
}
