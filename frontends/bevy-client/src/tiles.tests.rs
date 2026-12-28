//! Spec 0003 R2, through looks: a tile's colour is set by how its top looks, and its shade by
//! its height. Spec 0006 3a.4: the tiles are a region's tops at tile centres.
use super::*;
use form::{RegionIndex, VolumeSample};
use quantities::spatial::{SurfaceDistance, WorldPosition};

fn metres(value: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(value).expect("test value is a valid coordinate")
}

/// Shades tops from 0 m (darkest) to 2 m (lightest).
fn shading() -> Shading {
    Shading {
        lowest: metres(0.0),
        highest: metres(2.0),
    }
}

fn colour_of(elevation: f64, look: Look) -> Rgb {
    let top = Top {
        at: WorldPosition::new(metres(0.5), metres(0.5), metres(elevation)),
        look,
    };
    tile_colour(&top, shading())
}

#[test]
fn earthy_and_stony_tops_are_drawn_differently() {
    assert_ne!(colour_of(1.0, Look::Earthy), colour_of(1.0, Look::Stony));
}

#[test]
fn a_higher_top_is_drawn_lighter() {
    for look in [Look::Earthy, Look::Stony] {
        let low = colour_of(0.5, look);
        let high = colour_of(1.5, look);

        assert!(high.red > low.red, "{look:?}: {high:?} vs {low:?}");
        assert!(high.green > low.green, "{look:?}: {high:?} vs {low:?}");
        assert!(high.blue > low.blue, "{look:?}: {high:?} vs {low:?}");
    }
}

#[test]
fn tops_beyond_the_range_are_shaded_as_its_ends() {
    assert_eq!(colour_of(-3.0, Look::Stony), colour_of(0.0, Look::Stony));
    assert_eq!(colour_of(7.0, Look::Stony), colour_of(2.0, Look::Stony));
}

/// Region (0, 0, 0) seen as an earthy floor with its top at 0 m: a top on every one of its
/// 16 × 16 sample columns.
fn floor() -> SampledVolume {
    let mut samples = Vec::new();
    // 20 a side: its 16 and a two-sample apron each side (Decision 0117-1).
    for _x in 0..20 {
        for _y in 0..20 {
            for k in 0..20_u32 {
                let z = -0.5 + f64::from(k) * 0.25;
                let distance = SurfaceDistance::from_metres(z).expect("finite");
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
fn only_tops_at_a_tile_centre_inside_the_grid_are_tiles() {
    // Three 1 m tiles by two from the origin: centres at x 0.5, 1.5, 2.5 and y 0.5, 1.5.
    let grid = ColumnGrid {
        min_x: metres(0.0),
        min_y: metres(0.0),
        spacing: WorldDistance::from_metres(1.0).expect("1 m is a distance"),
        columns: 3,
        rows: 2,
    };

    let tops = tile_tops(&floor(), &grid);

    let centres: Vec<(f64, f64)> = tops
        .iter()
        .map(|top| (top.at.x.metres(), top.at.y.metres()))
        .collect();
    assert_eq!(
        centres,
        [
            (0.5, 0.5),
            (0.5, 1.5),
            (1.5, 0.5),
            (1.5, 1.5),
            (2.5, 0.5),
            (2.5, 1.5)
        ]
    );
}

#[test]
fn the_room_layout_is_ten_tiles_by_eight_shaded_to_two_metres() {
    let layout = room_layout();
    assert_eq!((layout.grid.columns, layout.grid.rows), (10, 8));
    assert_eq!(layout.shading, shading());
}
