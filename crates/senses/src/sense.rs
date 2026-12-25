use game_sim::world::{EntityId, World, WorldError};
use observation::{Noticed, Observation, SenseKind};

use super::observer_of;

/// One creature's way of perceiving: reads the world's state and reports what that observer
/// makes of it, as observations (Decision 0021-1).
///
/// A sense implements only [`notice`](Sense::notice), its own rule. The shared
/// [`observe`](Sense::observe) turns what it noticed into observations.
///
/// `Send + Sync`, so a session holding a character's senses can be shared or moved between
/// threads, as `api::Session` requires.
pub trait Sense: Send + Sync {
    /// Which sense this is.
    fn kind(&self) -> SenseKind;
    /// Whose sense it is.
    fn observer(&self) -> EntityId;
    /// What it makes out now: each sense's own rule.
    fn notice(&mut self, world: &World) -> Vec<Noticed>;

    /// Written once for every sense: checks the observer exists, then stamps who, which
    /// sense and when onto each thing noticed.
    ///
    /// # Errors
    /// - [`WorldError::UnknownEntity`] if its observer isn't a creature in `world`.
    fn observe(&mut self, world: &World) -> Result<Vec<Observation>, WorldError> {
        world
            .position_of(self.observer())
            .ok_or(WorldError::UnknownEntity)?;
        let (observer, sense, when) = (observer_of(self.observer()), self.kind(), world.now());
        Ok(self
            .notice(world)
            .into_iter()
            .map(|noticed| Observation {
                observer,
                sense,
                when,
                noticed,
            })
            .collect())
    }
}
