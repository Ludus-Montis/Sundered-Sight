//! A **throwaway** adapter from simulation truth to coloured tiles (spec 0003).
//!
//! This is **not** the observation API. It reads `game_sim`'s terrain truth directly, which
//! a frontend must never do: frontends will get observations through an API layer, never
//! truth (`CLAUDE.md`, Decision 0006). The API replaces this module when it arrives.
mod colour;
mod room;
mod tiles;

pub use colour::{Rgb, Shading, tile_colour};
pub use room::{Room, dungeon_room};
pub use tiles::{ColumnGrid, Tile, top_tiles};
