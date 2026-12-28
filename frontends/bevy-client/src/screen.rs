//! Where things are drawn: the room's tiles and continuous world X/Y, in pixels.

use crate::tiles::TILE_SIZE;
use bevy::math::Vec2;
use quantities::spatial::{WorldCoordinate, WorldDistance, WorldPosition};

/// Where the room is centred on screen.
const ROOM_CENTRE: Vec2 = Vec2::ZERO;

/// How close to a tile's centre, as a fraction of its width, counts as on it.
const ON_CENTRE: f64 = 1e-9;

/// The screen's grid of square tiles, laid out from its corner along +X and +Y: where tiles go
/// and what counts as a tile's centre. Presentation only: it reads nothing from the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnGrid {
    /// The X of the grid's corner: the low edge of column 0.
    pub min_x: WorldCoordinate,
    /// The Y of the grid's corner: the low edge of row 0.
    pub min_y: WorldCoordinate,
    /// The width of each tile, along both X and Y.
    pub spacing: WorldDistance,
    /// How many tiles across, along +X.
    pub columns: u32,
    /// How many rows, along +Y.
    pub rows: u32,
}

impl ColumnGrid {
    /// Whether `at`'s X and Y lie at the centre of one of the grid's tiles.
    pub fn is_tile_centre(&self, at: WorldPosition) -> bool {
        let on_centre = |coordinate: WorldCoordinate, min: WorldCoordinate, count: u32| {
            let along = (coordinate.metres() - min.metres()) / self.spacing.metres() - 0.5;
            let nearest = along.round();
            (along - nearest).abs() < ON_CENTRE && (0.0..f64::from(count)).contains(&nearest)
        };
        on_centre(at.x, self.min_x, self.columns) && on_centre(at.y, self.min_y, self.rows)
    }
}

/// Where a world X/Y is drawn, at any point between the tiles' centres.
///
/// A tile's centre is half a spacing in from its low edge, so a point that far in lands
/// exactly on its tile.
pub fn world_to_screen(grid: &ColumnGrid, position: WorldPosition) -> Vec2 {
    let columns_along = |coordinate: WorldCoordinate, min: WorldCoordinate| {
        ((coordinate.metres() - min.metres()) / grid.spacing.metres() - 0.5) as f32
    };
    grid_to_screen(
        grid,
        columns_along(position.x, grid.min_x),
        columns_along(position.y, grid.min_y),
    )
}

/// Where a point `column` columns and `row` rows along the grid is drawn, counting from
/// column 0's centre; fractions lie between centres.
fn grid_to_screen(grid: &ColumnGrid, column: f32, row: f32) -> Vec2 {
    ROOM_CENTRE
        + Vec2::new(
            offset_from_middle(column, grid.columns as f32),
            offset_from_middle(row, grid.rows as f32),
        )
}

/// How far `index` of `count` sits from the middle of its row or column, in pixels.
fn offset_from_middle(index: f32, count: f32) -> f32 {
    (index - (count - 1.0) / 2.0) * TILE_SIZE
}

#[cfg(test)]
#[path = "screen.tests.rs"]
mod tests;
