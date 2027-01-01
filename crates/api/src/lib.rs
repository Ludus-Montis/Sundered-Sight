//! The session a frontend drives: the player's commands and real time in, updates to the
//! character's view out (Decisions 0020-2, 0095-1, 0095-3); and what a frontend is, so a game
//! can run one without naming it (Decision 0112-2).
//!
//! A frontend depends on this crate, `view` and `quantities` only, so it can never reach
//! the truth; it draws what the updates tell it to.

mod command;
mod frontend;
mod frontend_error;
mod session;
mod update;

pub use command::{Command, Develop, Side};
pub use frontend::Frontend;
pub use frontend_error::FrontendError;
pub use session::Session;
pub use update::Update;
