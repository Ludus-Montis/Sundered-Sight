use game_sim::world::{World, WorldError};
use observation::Observation;

/// A way of perceiving: reads the world's state and reports what one observer makes of it (Decision 0021-1).
pub trait Sense {
    /// What this sense reports now.
    ///
    /// # Errors
    /// - [`WorldError::UnknownEntity`] if its observer isn't a creature in `world`.
    fn perceive(&mut self, world: &World) -> Result<Vec<Observation>, WorldError>;
}
