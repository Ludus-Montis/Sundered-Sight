//! The session a frontend drives: the player's commands and real time in, updates to the
//! character's view out (Decisions 0020-2, 0095-1, 0095-3).
//!
//! A frontend depends on this crate, `view` and `quantities` only, so it can never reach
//! the truth; it draws what the updates tell it to.
