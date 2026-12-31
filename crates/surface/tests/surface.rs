//! Spec 0006, 3a.6 M1, spike C: a region's surface, from its sampled volume alone
//! (`specs/0006-the-split.md`; Decision 0117-1).
//!
//! Written before the implementation, against the public API only. M1's six checks are the
//! client's, with the same names and thresholds: each region's `Surface` is turned into
//! world-space triangles and checked with `mesh-cases`. The rest pin the layout the client
//! copies into its mesh. Spec 0130 (3b.1) R12: each quad names its region's palette entry, the
//! one its edge's solid end was seen as, and the client reads it from that region's palette.
#![expect(
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "test helpers fail the test on invalid fixtures, and read a surface's own indices"
)]

use form::{
    EntryIndex, Feature, Palette, PerceivedColour, RegionIndex, SampledVolume, VolumeSample,
};
use mesh_cases::{
    Case, EARTH, STONE, Triangle, doubled_triangles, farthest_from_surface, nearest_corner,
    open_edges, wrong_colours,
};
use quantities::spatial::{SurfaceDistance, WorldCoordinate, WorldPosition};
use surface::{Surface, SurfaceParts};

const MESHED: [Case; 3] = [Case::Room, Case::Hills, Case::Gyroid];

fn world([x, y, z]: [f32; 3]) -> WorldPosition {
    let c = |m: f32| WorldCoordinate::from_metres(f64::from(m)).expect("a coordinate");
    WorldPosition::new(c(x), c(y), c(z))
}

/// The colour `volume`'s palette gives entry `seen`: a meshed face's is always a colour.
fn colour_in(volume: &SampledVolume, seen: EntryIndex) -> PerceivedColour {
    let features = volume
        .palette()
        .features(seen)
        .expect("an entry of its palette");
    features
        .iter()
        .find_map(|feature| match feature {
            Feature::Colour(colour) => Some(*colour),
            Feature::Hardness(_)
            | Feature::Roughness(_)
            | Feature::Coarseness(_)
            | Feature::Slipperiness(_) => None,
        })
        .expect("a solid face was seen in a colour")
}

/// The triangles of `volume`'s surface, from its indices: each takes the colour its quad's
/// palette entry gives, read from `volume`'s own palette.
fn triangles_of(surface: &Surface, volume: &SampledVolume) -> Vec<Triangle> {
    let corner = |i: u32| world(surface.points()[i as usize].metres());
    surface
        .indices()
        .chunks_exact(3)
        .map(|t| Triangle {
            corners: [corner(t[0]), corner(t[1]), corner(t[2])],
            colour: colour_in(volume, surface.entries()[t[0] as usize / 4]),
        })
        .collect()
}

fn triangles(case: Case) -> Vec<Triangle> {
    case.regions()
        .iter()
        .flat_map(|volume| triangles_of(&Surface::of(volume), volume))
        .collect()
}

/// `region`, solid below (or above) a flat top at `top`, its palette listing `colours` in
/// that order and its solid seen as `seen_as`.
fn flat_in(
    region: RegionIndex,
    (top, solid_below): (f64, bool),
    colours: &[[u8; 3]],
    seen_as: [u8; 3],
) -> SampledVolume {
    let mut palette = Palette::new();
    let mut entry = |srgb| {
        let feature = Feature::Colour(PerceivedColour::from_srgb(srgb));
        palette.entry_for(&[feature]).expect("room left")
    };
    for &colour in colours {
        entry(colour);
    }
    let solid = entry(seen_as);
    let min = region.sampled_bounds().expect("in the world").min();
    let mut samples = Vec::new();
    for _ in 0..20 {
        for _ in 0..20 {
            for k in 0..20_u32 {
                let z = min.z.metres() + f64::from(k) * 0.25;
                let d = if solid_below { z - top } else { top - z };
                let distance = SurfaceDistance::from_metres(d).expect("finite");
                let entry = if distance.is_solid() {
                    solid
                } else {
                    EntryIndex::NOTHING
                };
                samples.push(VolumeSample { distance, entry });
            }
        }
    }
    SampledVolume::new(region, samples, palette).expect("every sample")
}

/// Region (0, 0, 0), solid below or above a flat top at `top`, seen as earth.
fn flat(top: f64, solid_below: bool) -> SampledVolume {
    flat_in(
        RegionIndex { x: 0, y: 0, z: 0 },
        (top, solid_below),
        &[],
        EARTH,
    )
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
fn a_volume_all_air_or_all_solid_draws_nothing() {
    // Region (0, 0, 0)'s samples run from -0.5 m to 4.25 m. A top at 4.25 m leaves its top
    // samples at exactly zero, which is solid: still no surface.
    for (top, solid_below, what) in [
        (-1.0, true, "all air"),
        (5.0, true, "all solid"),
        (4.25, true, "solid up to a top on its last samples"),
        (5.0, false, "all air, solid above"),
    ] {
        let surface = Surface::of(&flat(top, solid_below));
        assert!(surface.points().is_empty(), "{what}");
        assert!(surface.indices().is_empty(), "{what}");
    }
}

#[test]
fn a_surface_in_the_apron_is_left_to_the_region_beside() {
    // Region (0, 0, 0)'s own samples run from 0 m to 3.75 m; its apron reaches 0.5 m below
    // and past them. A top between its two low apron samples (-0.25 m and 0 m) crosses an
    // edge that starts below its own, and one between its two high ones (4 m and 4.25 m)
    // an edge that starts past them: the regions below and above draw those.
    for top in [-0.1, 4.1] {
        let surface = Surface::of(&flat(top, true));
        assert!(surface.points().is_empty(), "a top at {top} m");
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
fn each_quad_has_four_points_four_normals_one_palette_entry_and_two_triangles() {
    for case in MESHED {
        for volume in case.regions() {
            let surface = Surface::of(&volume);
            let quads = surface.entries().len();
            assert_eq!(surface.points().len(), 4 * quads, "{}", case.name());
            assert_eq!(surface.normals().len(), 4 * quads, "{}", case.name());
            assert_eq!(surface.indices().len(), 6 * quads, "{}", case.name());
            for (quad, triangles) in surface.indices().chunks_exact(6).enumerate() {
                let first = u32::try_from(4 * quad).expect("few quads");
                let mut used: Vec<u32> = triangles.iter().map(|i| i - first).collect();
                assert!(
                    used.iter().all(|&i| i < 4),
                    "its own corners: {triangles:?}"
                );
                used.sort_unstable();
                used.dedup();
                assert_eq!(used, [0, 1, 2, 3], "all four corners: {triangles:?}");
            }
        }
    }
}

#[test]
fn a_surfaces_parts_are_what_it_shows() {
    let surface = Case::Room
        .regions()
        .iter()
        .map(Surface::of)
        .find(|s| !s.entries().is_empty())
        .expect("the room has a surface");
    let (points, normals, entries, indices) = (
        surface.points().to_vec(),
        surface.normals().to_vec(),
        surface.entries().to_vec(),
        surface.indices().to_vec(),
    );
    let SurfaceParts {
        points: p,
        normals: n,
        entries: s,
        indices: i,
    } = surface.into_parts();
    assert_eq!((p, n, s, i), (points, normals, entries, indices));
}

#[test]
fn every_normal_is_its_faces_own() {
    for case in MESHED {
        for volume in case.regions() {
            let surface = Surface::of(&volume);
            for normals in surface.normals().chunks_exact(4) {
                let normal = normals[0].components();
                assert!(normals.iter().all(|n| *n == normals[0]), "flat");
                assert!((dot(normal, normal) - 1.0).abs() < 1e-4, "unit: {normal:?}");
            }
        }
    }
}

#[test]
fn triangles_face_their_normals_way_but_where_a_quad_folds() {
    // Dual Contouring folds a quad where a sharp edge is off the grid (Decision 0117-1):
    // none in the room, whose edges are on it, and at most 1% elsewhere.
    for (case, most) in [(Case::Room, 0), (Case::Hills, 1), (Case::Gyroid, 1)] {
        let (mut against, mut all) = (0, 0);
        for volume in case.regions() {
            let surface = Surface::of(&volume);
            let point = |i: u32| surface.points()[i as usize].metres();
            for t in surface.indices().chunks_exact(3) {
                let normal = surface.normals()[t[0] as usize].components();
                let (a, b, c) = (point(t[0]), point(t[1]), point(t[2]));
                all += 1;
                if dot(cross(sub(b, a), sub(c, a)), normal) < 0.0 {
                    against += 1;
                }
            }
        }
        assert!(
            against * 100 <= all * most,
            "{}: {against} of {all}",
            case.name()
        );
    }
}

#[test]
fn a_floor_faces_up_and_a_ceiling_faces_down() {
    for (solid_below, up) in [(true, 1.0), (false, -1.0)] {
        let surface = Surface::of(&flat(1.1, solid_below));
        assert_eq!(surface.entries().len(), 16 * 16, "one quad per own column");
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

#[test]
fn palettes_are_read_per_region() {
    // Two neighbours with one stone floor, whose palettes list earth and stone in different
    // orders: stone is a different entry in each, and each quad is read from its own region's
    // palette, so the seam shows no swap (Decision 0110-1's premortem).
    let west = flat_in(
        RegionIndex { x: 0, y: 0, z: 0 },
        (1.1, true),
        &[EARTH],
        STONE,
    );
    let east = flat_in(
        RegionIndex { x: 1, y: 0, z: 0 },
        (1.1, true),
        &[STONE, EARTH],
        STONE,
    );
    let (west_surface, east_surface) = (Surface::of(&west), Surface::of(&east));

    assert_ne!(
        west_surface.entries().first(),
        east_surface.entries().first(),
        "stone is a different entry in each region"
    );
    let stone = PerceivedColour::from_srgb(STONE);
    for (surface, volume) in [(&west_surface, &west), (&east_surface, &east)] {
        let colours: Vec<_> = triangles_of(surface, volume)
            .iter()
            .map(|t| t.colour)
            .collect();
        assert!(!colours.is_empty());
        assert!(colours.iter().all(|c| *c == stone), "every face is stone");
    }
}
