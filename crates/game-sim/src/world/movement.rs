use super::{Character, Intent, Terrain, WorldPosition};

pub(super) fn next_position(_terrain: &Terrain, character: &Character) -> WorldPosition {
    match character.intent {
        Intent::Stand => character.position,
        Intent::Move(_direction) => character.position,
    }
}
