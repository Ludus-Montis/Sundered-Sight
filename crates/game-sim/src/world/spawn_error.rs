/// Why a creature can't be spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpawnError {
    /// No ground within the creature's step height of where it was asked to stand, with room
    /// for its body above it.
    NoGround,
    /// No creature IDs remain available for spawning.
    NoIdsLeft,
}

impl std::fmt::Display for SpawnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoGround => {
                "no ground within the creature's step height, with room for its body above it"
            }
            Self::NoIdsLeft => "no creature ids are left",
        })
    }
}

impl std::error::Error for SpawnError {}
