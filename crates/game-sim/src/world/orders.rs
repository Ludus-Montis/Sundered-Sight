//! How a creature is told to carry itself, beyond where to go: which way to look, and whether
//! to run (spec 0184, 4.1 points 9 and 14).

use super::{EntityId, World, WorldError};
use crate::spatial::Direction;

impl World {
    /// Tells the creature with `id` to look along `towards`'s horizontal part: it turns to face
    /// that way, not its move, from the next [`step`](Self::step), and walks any way, slower
    /// sideways and backwards (spec 0184, 4.1 point 9). A look straight up or down changes
    /// nothing.
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn look(&mut self, id: EntityId, towards: Direction) -> Result<(), WorldError> {
        let creature = self.creature_mut(id)?;
        if let Ok(level) = Direction::from_components(towards.x(), towards.y(), 0.0) {
            creature.look = Some(level);
        }
        Ok(())
    }

    /// Tells the creature with `id` to run, or to walk again: from the next
    /// [`step`](Self::step), its legs bring it to its running speed rather than its walking
    /// speed, by the same strength, and the same shares slow it sideways and backwards (spec
    /// 0184, 4.1 point 14).
    ///
    /// # Errors
    ///
    /// - [`WorldError::UnknownEntity`] if no creature has `id`.
    pub fn run(&mut self, id: EntityId, running: bool) -> Result<(), WorldError> {
        self.creature_mut(id)?.running = running;
        Ok(())
    }
}
