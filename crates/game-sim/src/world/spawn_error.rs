/// Why a creature can't be spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpawnError {
    /// No room for the creature's body where it was asked to be: it would overlap solid.
    NoRoom,
    /// No creature IDs remain available for spawning.
    NoIdsLeft,
}

impl std::fmt::Display for SpawnError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoRoom => "no room for the creature's body there: it would overlap solid",
            Self::NoIdsLeft => "no creature ids are left",
        })
    }
}

impl std::error::Error for SpawnError {}
