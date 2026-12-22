use game_sim::terrain::{Surface, Terrain};
use quantities::spatial::{WorldCoordinate, WorldDistance};

/// A rectangle of square columns to sample, laid out from its corner along +X and +Y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColumnGrid {
    /// The X of the grid's corner: the low edge of column 0.
    pub min_x: WorldCoordinate,
    /// The Y of the grid's corner: the low edge of row 0.
    pub min_y: WorldCoordinate,
    /// The width of each column, along both X and Y.
    pub spacing: WorldDistance,
    /// How many columns across, along +X.
    pub columns: u32,
    /// How many rows, along +Y.
    pub rows: u32,
}

impl ColumnGrid {
    /// The X and Y of the centre of `column` in `row`, or `None` if it lies outside the world.
    fn centre(&self, column: u32, row: u32) -> Option<(WorldCoordinate, WorldCoordinate)> {
        let along = |min: WorldCoordinate, index: u32| {
            let metres = min.metres() + (f64::from(index) + 0.5) * self.spacing.metres();
            WorldCoordinate::from_metres(metres).ok()
        };
        Some((along(self.min_x, column)?, along(self.min_y, row)?))
    }
}

/// What to draw for one column: the highest surface in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tile {
    pub column: u32,
    pub row: u32,
    pub top: Surface,
}

/// A tile for every column of `grid` that has a surface, row by row from the corner.
///
/// Each column is sampled once, at its centre.
pub fn top_tiles(terrain: &Terrain, grid: &ColumnGrid) -> Vec<Tile> {
    (0..grid.rows)
        .flat_map(|row| (0..grid.columns).map(move |column| (column, row)))
        .filter_map(|(column, row)| {
            let (x, y) = grid.centre(column, row)?;
            let top = terrain.surfaces_at(x, y).into_iter().next()?;
            Some(Tile { column, row, top })
        })
        .collect()
}

#[cfg(test)]
#[path = "tiles.tests.rs"]
mod tests;
