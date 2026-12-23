//! The senses: each reads the simulation's state and makes observations of it for one
//! observer (Decisions 0021-1, 0086-1).
//!
//! `game-sim` is the physical world and only reports its state; a sense decides what an
//! observer makes of it. Nothing here changes the world.

mod noticed;
mod observer;
mod sense;
mod sight;
mod tracker;

pub use noticed::Noticed;
pub use observer::observer_of;
pub use sense::Sense;
pub use sight::Sight;
pub use tracker::Tracker;
