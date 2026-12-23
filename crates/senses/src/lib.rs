//! The senses: each reads the simulation's state and makes observations of it for one
//! observer (Decisions 0021-1, 0086).
//!
//! `game-sim` is the physical world and only reports its state; a sense decides what an
//! observer makes of it. Nothing here changes the world.

mod handles;
mod sense;
mod sight;

use handles::Handles;
pub use sense::Sense;
pub use sight::Sight;
