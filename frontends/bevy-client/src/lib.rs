//! The Bevy client (Decisions 0047, 0112-2): it draws what an `api::Session` sends, and turns
//! the player's keys into commands. It never sees the world: it depends only on `api`,
//! `view`, `form` and `quantities`.
