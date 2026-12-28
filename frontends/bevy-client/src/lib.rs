//! The Bevy client (Decisions 0047, 0112-2): it draws what an `api::Session` sends, and turns
//! the player's keys into commands. It never sees the world: it depends only on `api`,
//! `view`, `form` and `quantities`.

pub mod capture;
pub mod keys;
// THROWAWAY until 3a.5: public only while the spike draws with them; private once it goes.
pub mod screen;
pub mod tiles;
