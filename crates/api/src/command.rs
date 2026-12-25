use quantities::spatial::Direction;

/// What the player tells their character (Decision 0095-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Move that way, in whatever way the character gets about.
    Move(Direction),
    /// Stop trying to move.
    Stop,
}
