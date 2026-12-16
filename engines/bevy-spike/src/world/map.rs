// How large each tile appears on screen.
pub const TILE_SIZE: f32 = 44.0;

// The gap between tiles, to make the grid visible.
pub const TILE_GAP: f32 = 2.0;

// Our hand-authored test environment.
// Each character represents one cell.
const MAP_ROWS: [&str; 10] = [
    "################",
    "#..............#",
    "#..T.....^^R...#",
    "#..T..~~~^^R...#",
    "#..T..~~~..R...#",
    "#..............#",
    "#....RR........#",
    "#..........~...#",
    "#.........~~...#",
    "################",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerrainType {
    Grass,
    Tree,
    Water,
    Rock,
    Boundary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub terrain: TerrainType,
    pub ground_z: i16,
}

pub struct Map {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

// Construct our initial forest clearing.
impl Map {
    pub fn forest_clearing() -> Self {
        Self::from_rows(&MAP_ROWS)
    }

    pub fn from_rows(rows: &[&str]) -> Self {
        assert!(!rows.is_empty(), "Map must contain at least one row");

        let width = rows[0].chars().count();
        let height = rows.len();

        assert!(width > 0, "Map rows cannot be empty");

        let mut cells = Vec::with_capacity(width * height);

        for row in rows {
            assert_eq!(
                row.chars().count(),
                width,
                "Map rows must all have the same width"
            );

            for symbol in row.chars() {
                let cell = match symbol {
                    '.' => Cell {
                        terrain: TerrainType::Grass,
                        ground_z: 0,
                    },
                    'T' => Cell {
                        terrain: TerrainType::Tree,
                        ground_z: 0,
                    },
                    '~' => Cell {
                        terrain: TerrainType::Water,
                        ground_z: 0,
                    },
                    'R' => Cell {
                        terrain: TerrainType::Rock,
                        ground_z: 0,
                    },
                    '^' => Cell {
                        terrain: TerrainType::Rock,
                        ground_z: 2,
                    },
                    '#' => Cell {
                        terrain: TerrainType::Boundary,
                        ground_z: 0,
                    },
                    other => panic!("Unknown map character: {other}"),
                };

                cells.push(cell);
            }
        }

        Self {
            width,
            height,
            cells,
        }
    }

    pub fn cell_at(&self, x: i32, y: i32) -> Option<&Cell> {
        if x < 0 || y < 0 {
            return None;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return None;
        }

        self.cells.get(y * self.width + x)
    }
}

#[cfg(test)]
#[path = "map.tests.rs"]
mod tests;
