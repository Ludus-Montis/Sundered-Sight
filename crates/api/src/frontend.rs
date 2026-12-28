use super::{FrontendError, Session};

/// What runs the game for the player: it draws what a [`Session`] sends and drives it with the
/// player's commands and real time (Decision 0112-2). A binary picks one and hands it to the
/// game, which names none.
pub trait Frontend {
    /// Runs the game until the player quits, driving `session`.
    ///
    /// # Errors
    /// - [`FrontendError`] if the frontend can't start, or stops on a failure.
    fn run(self: Box<Self>, session: Box<dyn Session>) -> Result<(), FrontendError>;
}
