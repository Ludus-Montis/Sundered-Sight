//! Spec 0002: the terrain interface (`specs/0002-terrain-interface.md`).
//! Also spec 0006 (3a.4) R1: the terrain reports itself to senses (`specs/0006-the-split.md`).
//!
//! Written before the implementation. Sections follow the spec's requirements (R1–R5).
//! Fills span x and y from -5 m to 5 m and the checks stay near x = y = 0, so none falls
//! within a grid spacing of a fill's sides, where corners round off. Expected elevations
//! are exactly representable, and flat faces interpolate exactly, so `Surface` values are
//! compared exactly.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use game_sim::terrain::{Surface, Terrain, TerrainError, TerrainSample};
use quantities::spatial::{
    SurfaceDistance, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition,
};

/// The materials these tests fill with, soil and rock, from one table (spec 0130, 3b.1 R2).
fn materials() -> Materials {
    let substance = |hardness, roughness, coarseness, slipperiness| Substance {
        hardness: Hardness::from_scale(hardness).expect("test hardness is on the scale"),
        roughness: Fraction::new(roughness).expect("test fraction lies from 0 to 1"),
        coarseness: Fraction::new(coarseness).expect("test fraction lies from 0 to 1"),
        slipperiness: Fraction::new(slipperiness).expect("test fraction lies from 0 to 1"),
    };
    let appearance = |red, green, blue| Appearance {
        colour: SrgbColour { red, green, blue },
        substance: substance(6.0, 0.6, 0.35, 0.15),
    };
    let entry = |scale, appearance: &str| MaterialEntry {
        substance: substance(scale, 0.6, 0.35, 0.15),
        appearance: appearance.to_owned(),
    };
    Materials::new(
        vec![
            ("earth".to_owned(), appearance(0x9e, 0x6b, 0x3d)),
            ("grey-stone".to_owned(), appearance(0xc7, 0xc7, 0xbd)),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, "earth")),
            ("rock".to_owned(), entry(6.0, "grey-stone")),
        ],
    )
    .expect("the test materials are valid")
}

/// Soil's id: the same in every table built from the same content.
fn soil() -> MaterialId {
    materials()
        .material_named("soil")
        .expect("the test materials have soil")
}

/// Rock's id.
fn rock() -> MaterialId {
    materials()
        .material_named("rock")
        .expect("the test materials have rock")
}

fn metres(value: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(value).expect("test value is a valid coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(metres(x), metres(y), metres(z))
}

fn region(min: (f64, f64, f64), max: (f64, f64, f64)) -> WorldBounds {
    WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered")
}

/// A layer 10 m by 10 m around the origin, from `bottom` up to `top`.
fn slab(bottom: f64, top: f64) -> WorldBounds {
    region((-5.0, -5.0, bottom), (5.0, 5.0, top))
}

fn terrain(spacing: f64) -> Terrain {
    let spacing = WorldDistance::from_metres(spacing).expect("test spacing is a distance");
    Terrain::new(spacing).expect("test spacing is above zero")
}

fn surface(elevation: f64, material: MaterialId) -> Surface {
    Surface {
        elevation: metres(elevation),
        material,
    }
}

fn surfaces(terrain: &Terrain, x: f64, y: f64) -> Vec<Surface> {
    terrain.surfaces_at(metres(x), metres(y))
}

// R1: Terrain has a grid spacing above zero, and starts empty.

#[test]
fn terrain_rejects_zero_spacing() {
    let zero = WorldDistance::from_metres(0.0).expect("zero is a distance");

    assert_eq!(Terrain::new(zero).err(), Some(TerrainError::ZeroSpacing));
}

#[test]
fn terrain_rejects_spacing_too_fine_for_the_world() {
    let too_fine = WorldDistance::from_metres(1e-12).expect("a tiny distance");
    let fine = WorldDistance::from_metres(1e-6).expect("a small distance");

    assert_eq!(Terrain::new(too_fine).err(), Some(TerrainError::TooFine));
    assert!(Terrain::new(fine).is_ok());
}

#[test]
fn new_terrain_is_empty() {
    let terrain = terrain(1.0);

    assert_eq!(terrain.sample(at(0.0, 0.0, 0.0)), None);
    assert_eq!(terrain.sample(at(-3.5, 12.25, -40.0)), None);
    assert!(surfaces(&terrain, 0.0, 0.0).is_empty());
}

// R2: Filling a region makes it solid; everywhere else stays empty.

#[test]
fn filled_space_is_solid() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.0), rock())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 0.0, 1.0)), Some(rock()));
    assert_eq!(terrain.sample(at(1.5, -2.5, 0.5)), Some(rock()));
}

#[test]
fn space_outside_a_fill_is_empty() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.0), rock())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 0.0, 3.5)), None, "above");
    assert_eq!(terrain.sample(at(0.0, 0.0, -1.5)), None, "below");
    assert_eq!(terrain.sample(at(7.0, 0.0, 1.0)), None, "beside");
}

#[test]
fn sampling_works_in_negative_space() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(region((-20.0, -20.0, -12.0), (-10.0, -10.0, -8.0)), soil())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(-15.0, -15.0, -10.0)), Some(soil()));
    assert_eq!(terrain.sample(at(-15.0, -15.0, -6.5)), None, "above");
    assert_eq!(terrain.sample(at(-7.5, -15.0, -10.0)), None, "beside");
}

#[test]
fn a_fill_of_zero_thickness_is_refused() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(-1.0, 0.0), soil())
        .expect("test fills have volume");
    let (extent, revision) = (terrain.extent(), terrain.revision());

    assert_eq!(
        terrain.fill(slab(3.0, 3.0), rock()),
        Err(TerrainError::NoVolume)
    );

    assert_eq!(terrain.sample(at(0.0, 0.0, 3.0)), None, "nothing is filled");
    assert_eq!(surfaces(&terrain, 0.0, 0.0), [surface(0.0, soil())]);
    assert_eq!(terrain.extent(), extent, "the extent doesn't grow");
    assert_eq!(terrain.revision(), revision, "senses don't look again");
}

// R3: Terrain is smooth: faces between grid points stay where they were placed.

#[test]
fn a_top_between_grid_points_is_not_snapped_to_the_grid() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.25), rock())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 0.0, 2.2)), Some(rock()));
    assert_eq!(terrain.sample(at(0.0, 0.0, 2.3)), None);
}

#[test]
fn a_side_between_grid_points_is_not_snapped_to_the_grid() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(region((-5.0, -5.0, 0.0), (4.25, 5.0, 4.0)), rock())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(4.2, 0.0, 2.0)), Some(rock()));
    assert_eq!(terrain.sample(at(4.3, 0.0, 2.0)), None);
}

#[test]
fn a_side_facing_along_y_is_not_snapped_to_the_grid() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(region((-5.0, -5.0, 0.0), (5.0, 4.25, 4.0)), rock())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 4.2, 2.0)), Some(rock()));
    assert_eq!(terrain.sample(at(0.0, 4.3, 2.0)), None);
}

// R4: Materials stack vertically; a later fill replaces the material it covers.

#[test]
fn materials_stack_vertically() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 4.0), rock())
        .expect("test fills have volume");
    terrain
        .fill(slab(4.0, 6.0), soil())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 0.0, 1.0)), Some(rock()));
    assert_eq!(terrain.sample(at(0.0, 0.0, 5.0)), Some(soil()));
}

#[test]
fn a_later_fill_replaces_the_material_it_covers() {
    let mut terrain = terrain(0.5);
    terrain
        .fill(slab(0.0, 6.0), rock())
        .expect("test fills have volume");
    terrain
        .fill(slab(1.0, 3.0), soil())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 0.0, 0.25)), Some(rock()));
    assert_eq!(terrain.sample(at(0.0, 0.0, 2.0)), Some(soil()));
    assert_eq!(terrain.sample(at(0.0, 0.0, 4.5)), Some(rock()));
}

// R5: The surfaces at an X/Y are every upward-facing top there, highest first.

#[test]
fn flat_ground_has_one_surface_at_its_top() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.0), rock())
        .expect("test fills have volume");

    assert_eq!(surfaces(&terrain, 0.0, 0.0), [surface(2.0, rock())]);
}

#[test]
fn a_top_between_grid_points_is_reported_exactly() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.25), rock())
        .expect("test fills have volume");

    let expected = [surface(2.25, rock())];
    assert_eq!(surfaces(&terrain, 0.0, 0.0), expected, "on a grid column");
    assert_eq!(
        surfaces(&terrain, 0.25, -0.75),
        expected,
        "between grid columns"
    );
}

#[test]
fn finer_spacing_places_tops_as_exactly() {
    let mut terrain = terrain(0.25);
    terrain
        .fill(slab(0.0, 1.125), soil())
        .expect("test fills have volume");

    assert_eq!(surfaces(&terrain, 0.0, 0.0), [surface(1.125, soil())]);
}

#[test]
fn the_top_material_names_the_surface() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 3.5), rock())
        .expect("test fills have volume");
    terrain
        .fill(slab(3.5, 5.0), soil())
        .expect("test fills have volume");

    assert_eq!(surfaces(&terrain, 0.0, 0.0), [surface(5.0, soil())]);
}

#[test]
fn a_seam_between_fills_is_not_a_surface() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.0), rock())
        .expect("test fills have volume");
    terrain
        .fill(slab(2.0, 3.0), soil())
        .expect("test fills have volume");

    assert_eq!(terrain.sample(at(0.0, 0.0, 2.5)), Some(soil()));
    assert_eq!(surfaces(&terrain, 0.0, 0.0), [surface(3.0, soil())]);
}

#[test]
fn stacked_surfaces_are_listed_highest_first() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.0), rock())
        .expect("test fills have volume");
    terrain
        .fill(slab(5.0, 6.5), soil())
        .expect("test fills have volume");

    assert_eq!(
        surfaces(&terrain, 0.0, 0.0),
        [surface(6.5, soil()), surface(2.0, rock())]
    );
}

#[test]
fn columns_beside_a_fill_have_no_surfaces() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(slab(0.0, 2.0), rock())
        .expect("test fills have volume");

    assert!(surfaces(&terrain, 8.0, 0.0).is_empty());
}

#[test]
fn a_column_just_past_a_side_has_no_surfaces() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(region((-5.0, -5.0, 0.0), (4.25, 4.25, 4.0)), rock())
        .expect("test fills have volume");

    // Just inside, the top is there, lowered where the edge rounds off.
    let materials = |x, y| -> Vec<MaterialId> {
        surfaces(&terrain, x, y)
            .iter()
            .map(|s| s.material)
            .collect()
    };
    assert_eq!(materials(4.2, 0.0), [rock()], "inside, along x");
    assert_eq!(materials(0.0, 4.2), [rock()], "inside, along y");
    assert_eq!(surfaces(&terrain, 4.3, 0.0), [], "outside, along x");
    assert_eq!(surfaces(&terrain, 0.0, 4.3), [], "outside, along y");
}

#[test]
fn surfaces_work_in_negative_space() {
    let mut terrain = terrain(1.0);
    terrain
        .fill(region((-20.0, -20.0, -12.0), (-10.0, -10.0, -7.5)), rock())
        .expect("test fills have volume");

    assert_eq!(surfaces(&terrain, -15.0, -15.0), [surface(-7.5, rock())]);
}

// Spec 0006, 3a.4 R1: the terrain reports itself to senses. At 0.25 m spacing, on a soil
// floor with its top at 0 m, quarter-metre distances are exact.

/// Terrain at 0.25 m with a soil floor 1 m thick, its top at 0 m.
fn floor() -> Terrain {
    let mut terrain = terrain(0.25);
    terrain
        .fill(slab(-1.0, 0.0), soil())
        .expect("test fills have volume");
    terrain
}

fn read(terrain: &Terrain, bounds: WorldBounds) -> Vec<TerrainSample> {
    let mut samples = Vec::new();
    terrain
        .read_block(bounds, &mut samples)
        .expect("test bounds lie on sample points");
    samples
}

fn distances(samples: &[TerrainSample]) -> Vec<f64> {
    samples.iter().map(|s| s.distance.metres()).collect()
}

fn sample(distance: f64, material: Option<MaterialId>) -> TerrainSample {
    TerrainSample {
        distance: SurfaceDistance::from_metres(distance).expect("test distance is finite"),
        material,
    }
}

#[test]
fn a_block_read_gives_every_sample_in_its_bounds() {
    // 3 sample points along x, 2 along y, 4 along z, edges included.
    let samples = read(&floor(), region((0.0, 0.0, -0.25), (0.5, 0.25, 0.5)));
    assert_eq!(samples.len(), 3 * 2 * 4);
}

#[test]
fn a_block_read_replaces_what_the_buffer_held() {
    let mut samples = vec![sample(9.0, None); 100];
    floor()
        .read_block(region((0.0, 0.0, 0.0), (0.0, 0.0, 0.25)), &mut samples)
        .expect("test bounds lie on sample points");
    assert_eq!(samples, [sample(0.0, Some(soil())), sample(0.25, None)]);
}

#[test]
fn a_block_read_lists_z_fastest_then_y_then_x() {
    // A rock shelf from y = 0.25 m, with its top at 0.5 m: the column at y = 0.25 m reads
    // differently from the one at y = 0, at both x.
    let mut terrain = floor();
    terrain
        .fill(region((-5.0, 0.25, 0.0), (5.0, 5.0, 0.5)), rock())
        .expect("test fills have volume");

    let samples = read(&terrain, region((0.0, 0.0, -0.25), (0.25, 0.25, 0.5)));

    let open = [-0.25, 0.0, 0.25, 0.25];
    let shelf = [-0.25, 0.0, 0.0, 0.0];
    let expected: Vec<f64> = [open, shelf, open, shelf].concat();
    assert_eq!(distances(&samples), expected);
}

#[test]
fn a_block_read_gives_signed_distances_and_materials() {
    let samples = read(&floor(), region((0.0, 0.0, -0.25), (0.0, 0.0, 0.75)));
    assert_eq!(
        samples,
        [
            sample(-0.25, Some(soil())),
            sample(0.0, Some(soil())),
            sample(0.25, None),
            sample(0.25, None),
            sample(0.25, None),
        ],
        "a sample below, on and above the top; farther up, at most one spacing"
    );
}

#[test]
fn a_corner_that_rounding_puts_just_below_a_sample_point_is_on_it() {
    // At 0.1 m spacing, 0.3 m is three samples along, but 0.3 / 0.1 is 2.9999999999999996:
    // rounding puts it just below the point, which still counts as on it.
    let mut terrain = terrain(0.1);
    terrain
        .fill(slab(-1.0, 0.0), soil())
        .expect("test fills have volume");
    let samples = read(&terrain, region((0.0, 0.0, 0.0), (0.3, 0.0, 0.0)));
    assert_eq!(samples.len(), 4, "x at 0, 0.1, 0.2 and 0.3 m");
}

#[test]
fn a_block_off_the_sample_points_is_refused() {
    let mut samples = Vec::new();
    assert_eq!(
        floor().read_block(region((0.1, 0.0, 0.0), (0.5, 0.5, 0.5)), &mut samples),
        Err(TerrainError::OffGrid)
    );
}

#[test]
fn each_fill_raises_the_revision() {
    let mut terrain = terrain(0.25);
    let first = terrain.revision();
    terrain
        .fill(slab(-1.0, 0.0), soil())
        .expect("test fills have volume");
    let second = terrain.revision();
    terrain
        .fill(slab(0.0, 1.0), rock())
        .expect("test fills have volume");

    assert!(second > first, "the first fill raises it");
    assert!(terrain.revision() > second, "and so does the next");
}

#[test]
fn reading_leaves_the_revision_alone() {
    let terrain = floor();
    let before = terrain.revision();
    read(&terrain, region((0.0, 0.0, -0.25), (0.5, 0.5, 0.5)));
    let _ = terrain.sample(at(0.0, 0.0, -0.5));
    let _ = terrain.surfaces_at(metres(0.0), metres(0.0));
    assert_eq!(terrain.revision(), before);
}

#[test]
fn the_extent_holds_every_fill() {
    let mut terrain = floor();
    terrain
        .fill(region((2.0, -7.0, 0.0), (3.0, -6.0, 2.0)), rock())
        .expect("test fills have volume");
    assert_eq!(
        terrain.extent(),
        Some(region((-5.0, -7.0, -1.0), (5.0, 5.0, 2.0)))
    );
}

#[test]
fn empty_terrain_has_no_extent() {
    assert_eq!(terrain(0.25).extent(), None);
}

#[test]
fn terrain_reports_its_spacing() {
    let spacing = WorldDistance::from_metres(0.25).expect("test spacing is a distance");
    assert_eq!(terrain(0.25).spacing(), spacing);
}

// Spec 0184, 4.1: a jump asks about headroom a few centimetres at a time.

#[test]
fn a_column_answers_for_a_stretch_within_one_grid_cell() {
    let mut world = terrain(0.25);
    world
        .fill(slab(2.0, 2.5), soil())
        .expect("the slab has volume");
    let column = world.column(metres(0.0), metres(0.0));

    assert!(
        column.is_clear(metres(1.05), metres(1.15)),
        "open air, inside one cell"
    );
    assert!(
        !column.is_clear(metres(2.05), metres(2.15)),
        "solid, inside one cell"
    );
}
