//! Units and spatial types: coordinates, distances, positions, displacements, directions,
//! speeds and durations (Decision 0020-1).
//!
//! A type carries no truth by itself: which crate holds a value says what it means. A
//! position in `game-sim` is where something is; the same type in an update is where the
//! character believes it is.

pub mod motion;
mod numeric;
pub mod progress;
pub mod spatial;
pub mod time;
