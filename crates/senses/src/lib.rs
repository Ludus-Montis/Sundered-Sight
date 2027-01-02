//! The senses: each reads the simulation's state and makes observations of it for one
//! observer (Decisions 0021-1, 0086-1).
//!
//! `game-sim` is the physical world and only reports its state; a sense decides what an
//! observer makes of it. Nothing here changes the world.

mod appearance_features;
mod banding;
mod body_sense;
mod observer;
mod region_watch;
mod sense;
mod sight;
mod touch;
mod tracker;

pub use body_sense::BodySense;
pub use observer::observer_of;
use region_watch::RegionWatch;
pub use sense::Sense;
pub use sight::Sight;
pub use touch::Touch;
use tracker::Tracker;
