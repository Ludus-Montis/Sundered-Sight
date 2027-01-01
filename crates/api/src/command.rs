use quantities::spatial::Direction;

/// What the player tells their character (Decision 0095-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    /// Move that way, in whatever way the character gets about.
    Move(Direction),
    /// Stop trying to move.
    Stop,
    /// Look that way, as the player's camera looks: the character turns to face it, and moves
    /// any way, slower sideways and backwards (spec 0184, 4.1 point 9).
    Face(Direction),
    /// Run rather than walk, or walk again (spec 0184, 4.1 point 14).
    Run(bool),
    /// The press of a jump: holding it sets the push (spec 0184, 4.1 point 2).
    BeginJump,
    /// The release of a jump: it launches.
    Jump,
    /// A development command, to try things out while playing.
    Develop(Develop),
}

// THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3 and 4):
// pushes come from hits then, and the trial's toggles go once its choices are made.
/// A command for trying things out while playing: never part of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Develop {
    /// Push the character from that side of where it faces, at the session's strength.
    Push(Side),
    /// Try the next style of jump.
    CycleJumpStyle,
    /// Turn steering in the air on or off.
    ToggleAirSteering,
    /// Turn weighted walking on or off.
    ToggleWeighted,
    /// Put the character back where the session began, at rest (spec 0184, 4.1 point 12).
    Reset,
}

/// A side of the character, by where it faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Ahead of it: a push from here moves it back.
    Front,
    /// To its left: a push from here moves it to its right.
    Left,
    /// To its right.
    Right,
    /// Behind it: a push from here moves it forward.
    Behind,
}
