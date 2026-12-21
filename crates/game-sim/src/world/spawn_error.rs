/// Why a character can't be spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpawnError {
    /// No ground within the character's step height of where it was asked to stand, with room
    /// for its body above it.
    NoGround,
    /// No character IDs remain available for spawning.
    NoIdsLeft,
}
