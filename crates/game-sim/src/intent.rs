//! What an entity is trying to do: the instruction the world carries out each step.
use super::spatial::Direction;

/// What a character is trying to do, applied every step until it is replaced.
///
/// An intent is a standing instruction, not a single action: a character told to move
/// keeps moving each step until it is given another intent.
pub enum Intent {
    /// Stay where it is. Every character starts with this intent.
    Stand,
    /// Move towards `Direction`, in whatever way the character gets about.
    ///
    /// The intent says where to go, not how: the character's own abilities decide
    /// that. For now every character walks, at its walking speed, and only the
    /// horizontal part of the direction moves it: moving straight up goes nowhere.
    Move(Direction),
}
