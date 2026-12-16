use super::{Cell, Direction, Map, TerrainType, WorldPosition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveError {
    OutsideMap,
    ImpassableTerrain,
    TooSteep,
}

pub fn try_move(
    map: &Map,
    current: WorldPosition,
    direction: Direction,
) -> Result<WorldPosition, MoveError> {
    let (dx, dy) = direction.offset();

    let target_x = current.x + dx;
    let target_y = current.y + dy;

    let cell: &Cell = map
        .cell_at(target_x, target_y)
        .ok_or(MoveError::OutsideMap)?;

    let walkable = matches!(cell.terrain, TerrainType::Grass | TerrainType::Rock);

    if !walkable {
        return Err(MoveError::ImpassableTerrain);
    }

    let elevation_difference = (i32::from(cell.ground_z) - i32::from(current.elevation)).abs();

    if elevation_difference > 1 {
        return Err(MoveError::TooSteep);
    }

    Ok(WorldPosition {
        x: target_x,
        y: target_y,
        elevation: cell.ground_z,
    })
}

#[cfg(test)]
#[path = "movement.tests.rs"]
mod tests;
