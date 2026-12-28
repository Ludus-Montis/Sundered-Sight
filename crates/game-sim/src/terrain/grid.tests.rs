use super::{Grid, GridIndex, GridSpacing, Material, Sample, Surface};
use crate::spatial::{SurfaceDistance, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};

fn index_of(coordinate: f64, spacing: f64) -> i64 {
    let coordinate =
        WorldCoordinate::from_metres(coordinate).expect("test value is a valid coordinate");
    let world_distance =
        WorldDistance::from_metres(spacing).expect("test value is a valid distance");
    let spacing = GridSpacing::new(world_distance).expect("test value is a valid spacing");
    Grid::index_below(coordinate, spacing)
}

#[test]
fn a_coordinate_between_samples_gives_the_sample_below() {
    assert_eq!(index_of(2.5, 1.0), 2);
}

#[test]
fn a_coordinate_exactly_on_a_sample_gives_that_sample() {
    assert_eq!(index_of(2.0, 1.0), 2);
}

#[test]
fn a_negative_coordinate_between_samples_floors_rather_than_truncates() {
    assert_eq!(index_of(-0.5, 1.0), -1);
}

#[test]
fn a_negative_coordinate_exactly_on_a_sample_gives_that_sample() {
    assert_eq!(index_of(-1.0, 1.0), -1);
}

#[test]
fn a_fractional_spacing_divides_the_coordinate() {
    assert_eq!(index_of(0.3, 0.25), 1);
}

#[test]
fn the_world_limit_at_fine_spacing_needs_more_than_i32() {
    let index = index_of(WorldCoordinate::LIMIT_METRES, 0.25);

    assert_eq!(index, 4_000_000_000);
    assert!(index > i64::from(i32::MAX));
}

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a valid coordinate")
}

/// The box from (0, 0, 0) to (2, 2, 2).
fn two_metre_box() -> WorldBounds {
    let at = |m| WorldPosition::new(coordinate(m), coordinate(m), coordinate(m));
    WorldBounds::new(at(0.0), at(2.0)).expect("test bounds are ordered")
}

#[expect(
    clippy::float_cmp,
    reason = "these expectations are exactly representable and the arithmetic is exact"
)]
fn assert_exact(actual: f64, expected: f64) {
    assert_eq!(actual, expected);
}

// fill: what it stores, with 1 m spacing and the box from (0, 0, 0) to (2, 2, 2).

fn one_metre_grid() -> Grid {
    let spacing = WorldDistance::from_metres(1.0).expect("test value is a valid distance");
    Grid::new(GridSpacing::new(spacing).expect("test value is a valid spacing"))
}

fn region(min: (f64, f64, f64), max: (f64, f64, f64)) -> WorldBounds {
    let at = |(x, y, z)| WorldPosition::new(coordinate(x), coordinate(y), coordinate(z));
    WorldBounds::new(at(min), at(max)).expect("test bounds are ordered")
}

fn stored(grid: &Grid, x: i64, y: i64, z: i64) -> Option<Sample> {
    grid.sample_at(GridIndex::new(x, y, z))
}

fn surface_distance(metres: f64) -> SurfaceDistance {
    SurfaceDistance::from_metres(metres).expect("test value is finite")
}

fn solid(density: f64, material: Material) -> Sample {
    Sample {
        density: surface_distance(density),
        material: Some(material),
    }
}

#[test]
fn fill_stores_the_depth_of_points_inside() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    assert_eq!(stored(&grid, 1, 1, 1), Some(solid(-1.0, Material::Rock)));
}

#[test]
fn fill_makes_points_on_a_face_solid_at_zero() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    assert_eq!(stored(&grid, 1, 1, 2), Some(solid(0.0, Material::Rock)));
    assert_eq!(stored(&grid, 0, 1, 1), Some(solid(0.0, Material::Rock)));
}

#[test]
fn fill_stores_a_band_one_spacing_outside_without_material() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    let band = Some(Sample {
        density: surface_distance(1.0),
        material: None,
    });
    assert_eq!(stored(&grid, 1, 1, 3), band, "above");
    assert_eq!(stored(&grid, 1, -1, 1), band, "beside, in negative indices");
}

#[test]
fn fill_skips_points_further_out_than_one_spacing() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    assert_eq!(stored(&grid, 1, 1, 4), None, "two spacings above");
    assert_eq!(stored(&grid, 3, 3, 3), None, "off a corner, \u{221a}3 away");
}

#[test]
fn a_later_fill_keeps_the_smaller_density_and_sets_material_only_where_it_covers() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);
    grid.fill(region((0.0, 0.0, 2.0), (2.0, 2.0, 3.0)), Material::Soil);

    assert_eq!(
        stored(&grid, 1, 1, 1),
        Some(solid(-1.0, Material::Rock)),
        "untouched below"
    );
    assert_eq!(
        stored(&grid, 1, 1, 2),
        Some(solid(0.0, Material::Soil)),
        "the shared face"
    );
}

#[test]
fn fill_of_zero_thickness_stores_nothing() {
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 3.0), (2.0, 2.0, 3.0)), Material::Rock);

    assert_eq!(stored(&grid, 1, 1, 3), None);
}

// lerp: straight-line interpolation from `a` (t = 0) to `b` (t = 1).

#[test]
fn lerp_gives_each_end_and_the_middle() {
    let lerp = |t| Grid::lerp(surface_distance(-1.0), surface_distance(3.0), t).metres();
    assert_exact(lerp(0.0), -1.0);
    assert_exact(lerp(1.0), 3.0);
    assert_exact(lerp(0.5), 1.0);
}

#[test]
fn lerp_between_equal_values_is_exactly_that_value() {
    let quarter = surface_distance(-0.25);
    assert_exact(Grid::lerp(quarter, quarter, 0.3).metres(), -0.25);
}

#[test]
fn lerp_holds_a_fraction_a_hair_outside_zero_to_one() {
    let (a, b) = (surface_distance(-1.0), surface_distance(3.0));
    assert_exact(Grid::lerp(a, b, -1e-17).metres(), -1.0);
    assert_exact(Grid::lerp(a, b, 1.0 + 1e-15).metres(), 3.0);
}

// sample: interpolate the surrounding grid points; solid at zero or below.

fn sample(grid: &Grid, x: f64, y: f64, z: f64) -> Option<Material> {
    grid.sample(WorldPosition::new(
        coordinate(x),
        coordinate(y),
        coordinate(z),
    ))
}

#[test]
fn an_empty_grid_samples_as_open_air() {
    assert_eq!(sample(&one_metre_grid(), 0.5, 0.5, 0.5), None);
}

#[test]
fn sample_reads_a_filled_grid_point_and_between_points() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    assert_eq!(
        sample(&grid, 1.0, 1.0, 1.0),
        Some(Material::Rock),
        "on a point"
    );
    assert_eq!(
        sample(&grid, 0.5, 1.5, 0.25),
        Some(Material::Rock),
        "between points"
    );
    assert_eq!(sample(&grid, 1.0, 1.0, 2.5), None, "above the box");
}

#[test]
fn sample_takes_the_material_of_the_nearest_corner() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);
    grid.fill(region((0.0, 0.0, 2.0), (2.0, 2.0, 4.0)), Material::Soil);

    assert_eq!(sample(&grid, 1.0, 1.0, 1.25), Some(Material::Rock));
    assert_eq!(sample(&grid, 1.0, 1.0, 1.75), Some(Material::Soil));
}

#[test]
fn sample_takes_the_material_of_the_nearest_solid_corner() {
    // The top is at 2.75 m: at 2.6 m the point is solid, but its nearest corner (3 m)
    // is open air, so the material comes from the solid corner below.
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 0.0), (2.0, 2.0, 2.75)), Material::Rock);

    assert_eq!(sample(&grid, 1.0, 1.0, 2.6), Some(Material::Rock));
    assert_eq!(sample(&grid, 1.0, 1.0, 2.8), None);
}

#[test]
fn a_seam_between_fills_samples_as_solid() {
    // Both fills put the grid points on the shared face at exactly zero, so between them
    // the density is zero all the way: solid, because zero counts as solid.
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);
    grid.fill(region((0.0, 0.0, 2.0), (2.0, 2.0, 3.0)), Material::Soil);

    assert_eq!(sample(&grid, 1.0, 1.0, 2.5), Some(Material::Soil));
}

// Column::surfaces: interpolate the four columns around x, y; a surface is each step up from
// solid to open air, highest first.

#[test]
fn a_top_at_the_edge_of_the_world_is_reported_there() {
    // The band one spacing above this fill lies beyond the world limit.
    let limit = WorldCoordinate::LIMIT_METRES;
    let mut grid = one_metre_grid();
    grid.fill(
        region((-2.0, -2.0, limit - 2.0), (2.0, 2.0, limit)),
        Material::Rock,
    );

    let surfaces = grid.column(coordinate(0.0), coordinate(0.0)).surfaces();

    assert_eq!(
        surfaces,
        [Surface {
            elevation: coordinate(limit),
            material: Material::Rock,
        }]
    );
}

// Column::is_clear: open air above `above`, up to and including `up_to`, in the column at 1, 1.

fn is_clear(grid: &Grid, above: f64, up_to: f64) -> bool {
    grid.column(coordinate(1.0), coordinate(1.0))
        .is_clear(coordinate(above), coordinate(up_to))
}

#[test]
fn the_column_above_a_floor_is_clear() {
    // The floor's top face at 2 m reads solid at zero; leaving `above` out skips it.
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    assert!(is_clear(&grid, 2.0, 3.8));
}

#[test]
fn a_slab_overhead_blocks_the_column() {
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 3.0), (2.0, 2.0, 4.0)), Material::Rock);

    assert!(!is_clear(&grid, 1.0, 3.5));
}

#[test]
fn an_empty_range_is_clear_even_inside_rock() {
    let mut grid = one_metre_grid();
    grid.fill(two_metre_box(), Material::Rock);

    assert!(is_clear(&grid, 1.0, 1.0), "equal ends");
    assert!(is_clear(&grid, 1.5, 1.0), "inverted");
}

#[test]
fn a_thin_layer_between_half_spacing_samples_still_blocks() {
    // A layer from 2.9 m to 3.1 m is solid only near the grid height at 3 m: the
    // interpolated density is -0.1 there and positive at 2 m and 4 m. Half-spacing samples
    // from 2.25 m (2.75 m, 3.25 m, then 3.75 m) all land in open air either side of it.
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 2.9), (2.0, 2.0, 3.1)), Material::Rock);

    assert!(!is_clear(&grid, 2.25, 3.75));
}

#[test]
fn solid_just_above_the_top_of_the_range_does_not_block() {
    // A slab starting at 3.5 m lies above a range that ends at 3.25 m.
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 3.5), (2.0, 2.0, 4.5)), Material::Rock);

    assert!(is_clear(&grid, 1.0, 3.25));
}

#[test]
fn solid_reached_partway_into_the_top_cell_blocks() {
    // A slab from 3.4 m: the density is 0.4 at 3 m and -0.5 at 4 m, so at 3.8 m it is
    // -0.32. No stored height in the range is solid; only the top of the range is.
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 3.4), (2.0, 2.0, 4.5)), Material::Rock);

    assert!(!is_clear(&grid, 1.0, 3.8));
}

#[test]
fn a_ceiling_exactly_at_the_top_of_the_range_blocks() {
    // A slab from 3.5 m: halfway between 0.5 at 3 m and -0.5 at 4 m, the density at 3.5 m
    // is exactly zero, which is solid. The range includes its top.
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 3.5), (2.0, 2.0, 4.5)), Material::Rock);

    assert!(!is_clear(&grid, 1.0, 3.5));
}

#[test]
fn a_slab_with_faces_on_grid_heights_blocks() {
    // A slab from 2 m to 3 m reads zero at both faces and nowhere below zero; open air
    // above it at 3.5 m. Its zero-density faces inside the range are what block.
    let mut grid = one_metre_grid();
    grid.fill(region((0.0, 0.0, 2.0), (2.0, 2.0, 3.0)), Material::Rock);

    assert!(!is_clear(&grid, 1.0, 3.5));
}
