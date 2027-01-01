// THROWAWAY until the owner chooses the jump's style, steering in the air and weighted walking
// (spec 0184, 4.1 point 3): the choice stays, the rest goes.
/// How the character's jump and walking are being tried, to judge their feel (spec 0184, 4.1
/// point 3). Set by the session's development commands, for the character only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trial {
    /// How a jump's press and release work.
    pub jump: JumpStyle,
    /// The share of the walking speed it can steer with in the air: 0 for none.
    pub air_steering: f64,
    /// Whether walking speeds up and slows down by strength over mass, or at once.
    pub weighted: bool,
}

impl Default for Trial {
    /// The settled jump: push set before take-off, no steering, weighted walking.
    fn default() -> Self {
        Self {
            jump: JumpStyle::SetBeforeTakeOff,
            air_steering: 0.0,
            weighted: true,
        }
    }
}

/// How a jump's press and release work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpStyle {
    /// Holding sets the push, released to launch (spec 0184, 4.1 point 2).
    SetBeforeTakeOff,
    /// The press launches the full jump; a release while rising cuts the rise.
    ReleaseCutsRise,
    /// The press launches the full jump; the release does nothing.
    Fixed,
}
