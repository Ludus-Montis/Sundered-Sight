//! Where things are drawn: the room's columns and continuous world X/Y, in pixels.
use crate::terrain_view::{ColumnGrid, TILE_SIZE, Tile};
use bevy::math::Vec2;
use quantities::spatial::{WorldCoordinate, WorldPosition};

/// Where the room is centred on screen.
const ROOM_CENTRE: Vec2 = Vec2::ZERO;

/// Where `tile`'s column is drawn: its centre. Rows run up the screen, along the world's +Y.
pub fn tile_to_screen(grid: &ColumnGrid, tile: &Tile) -> Vec2 {
    grid_to_screen(grid, tile.column as f32, tile.row as f32)
}

/// Where a world X/Y is drawn, at any point between the columns' centres.
///
/// A column's centre is half a spacing in from its low edge, so a point that far in lands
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
