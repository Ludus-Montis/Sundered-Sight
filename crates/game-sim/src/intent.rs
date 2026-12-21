//! What an entity is trying to do: the instruction the world carries out each step.
use super::spatial::Direction;

/// What a character is trying to do, applied every step until it is replaced.
///
/// An intent is a standing instruction, not a single action: a character told to walk
/// keeps walking each step until it is given another intent.
pub enum Intent {
    /// Stay where it is. Every character starts with this intent.
    Stand,
    /// Walk at its walking speed towards `Direction`.
    ///
    /// Only the horizontal part of the direction moves the character: walking straight
    /// up goes nowhere.
    Walk(Direction),
}
