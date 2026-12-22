//! Spec 0003 R2: a tile's colour is set by its material, and its shade by its elevation.
use super::*;
use game_sim::terrain::{Material, Surface};
use quantities::spatial::WorldCoordinate;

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

fn colour_of(elevation: f64, material: Material) -> Rgb {
    let top = Surface {
        elevation: metres(elevation),
        material,
    };
    tile_colour(top, shading())
}

#[test]
fn soil_and_rock_are_drawn_differently() {
    assert_ne!(
        colour_of(1.0, Material::Soil),
        colour_of(1.0, Material::Rock)
    );
}

#[test]
fn a_higher_top_is_drawn_lighter() {
    for material in [Material::Soil, Material::Rock] {
        let low = colour_of(0.5, material);
        let high = colour_of(1.5, material);

        assert!(high.red > low.red, "{material:?}: {high:?} vs {low:?}");
        assert!(high.green > low.green, "{material:?}: {high:?} vs {low:?}");
        assert!(high.blue > low.blue, "{material:?}: {high:?} vs {low:?}");
    }
}

#[test]
fn tops_beyond_the_range_are_shaded_as_its_ends() {
    assert_eq!(
        colour_of(-3.0, Material::Rock),
        colour_of(0.0, Material::Rock)
    );
    assert_eq!(
        colour_of(7.0, Material::Rock),
        colour_of(2.0, Material::Rock)
    );
}
