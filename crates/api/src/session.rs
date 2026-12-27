use std::time::Duration;

use super::{Command, Update};

/// What a frontend drives: the player's commands and real time in, instructions for what
/// to draw out (Decisions 0020-2, 0095-3).
///
/// `Send + Sync`, so a frontend can hold it as a shared resource (Bevy) or step it on
/// another thread.
pub trait Session: Send + Sync {
    /// Tells the character what to do; it takes effect from the next tick.
    fn command(&mut self, command: Command);

    /// Lets `elapsed` of real time pass. The session steps the world in whole ticks and
    /// carries the rest; one call adds at most a fixed cap, so a freeze doesn't lurch the
    /// world forward.
    fn advance(&mut self, elapsed: Duration);

    /// How the character's view changed since the last call, as instructions, with
    /// positions blended to now.
    fn updates(&mut self) -> Vec<Update>;
}
