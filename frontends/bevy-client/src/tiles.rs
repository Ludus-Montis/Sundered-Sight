// THROWAWAY until 3a.6: 2D sprites drawn from region tops; a heightfield mesh per region
// replaces them.
//! The room's tiles, drawn from the regions the session sends: each region's tops at a tile's
//! centre, coloured by how they look and shaded by height (spec 0006, 3a.4).

use form::{Look, SampledVolume, Top};
use quantities::spatial::{WorldCoordinate, WorldDistance};

use crate::screen::ColumnGrid;

/// How large each tile appears on screen.
pub const TILE_SIZE: f32 = 44.0;

/// The gap between tiles, to make the grid visible.
pub const TILE_GAP: f32 = 2.0;

/// A colour in sRGB, each channel from 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgb {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
}

/// The elevations drawn darkest and lightest; tops beyond them are shaded as the nearer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shading {
    pub lowest: WorldCoordinate,
    pub highest: WorldCoordinate,
}

/// Where the room's tiles go on screen and how they are shaded: the client's own layout,
/// never read from the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub grid: ColumnGrid,
    pub shading: Shading,
}

/// How light the lowest top is drawn, as a share of its look's full colour.
const DARKEST: f32 = 0.45;

/// The room's layout: ten 1 m tiles by eight from the origin, shaded from 0 m to 2 m.
pub fn room_layout() -> Layout {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("the layout is in the world");
    Layout {
        grid: ColumnGrid {
            min_x: coordinate(0.0),
            min_y: coordinate(0.0),
            spacing: WorldDistance::from_metres(1.0).expect("1 m is a distance"),
            columns: 10,
            rows: 8,
        },
        shading: Shading {
            lowest: coordinate(0.0),
            highest: coordinate(2.0),
        },
    }
}

/// The tops of `volume` at a tile's centre inside `grid`: spec 0006 3a.4's same 1 m tiles.
/// Each is drawn as a tile, a higher one over a lower.
pub fn tile_tops(volume: &SampledVolume, grid: &ColumnGrid) -> Vec<Top> {
    volume
        .tops()
        .into_iter()
        .filter(|top| grid.is_tile_centre(top.at))
        .collect()
}

/// The colour of a tile whose top is `top`: its look's colour, lighter the higher it stands
/// within `shading`.
pub fn tile_colour(top: &Top, shading: Shading) -> Rgb {
    let base = look_colour(top.look);
    let lightness = DARKEST + (1.0 - DARKEST) * height_within(top.at.z, shading);
    Rgb {
        red: base.red * lightness,
        green: base.green * lightness,
        blue: base.blue * lightness,
    }
}

// THROWAWAY until 3b.1: appearance as data (Decision 0021-3) replaces these stand-in colours.
/// The colour of each stand-in look: soil's and rock's colours from spec 0003.
pub(crate) fn look_colour(look: Look) -> Rgb {
    match look {
        Look::Earthy => Rgb {
            red: 0.62,
            green: 0.42,
            blue: 0.24,
        },
        Look::Stony => Rgb {
            red: 0.78,
            green: 0.78,
            blue: 0.74,
        },
    }
}

/// Where `elevation` sits from `shading.lowest` (0) to `shading.highest` (1), clamped.
fn height_within(elevation: WorldCoordinate, shading: Shading) -> f32 {
    let span = shading.highest.metres() - shading.lowest.metres();
    if span <= 0.0 {
        return 1.0;
    }
    ((elevation.metres() - shading.lowest.metres()) / span).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
#[path = "tiles.tests.rs"]
mod tests;
