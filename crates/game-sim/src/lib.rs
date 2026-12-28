//! The headless simulation: world truth and the rules that change it.
//!
//! No engine (Bevy, Fyrox, …) is a dependency of this crate. Frontends never read it
//! directly; they will receive observations through a separate API layer.

pub mod intent;
pub mod materials;
pub mod terrain;
pub mod world;

use quantities::{motion, spatial, time};
