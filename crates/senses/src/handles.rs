use std::collections::BTreeMap;

use game_sim::world::EntityId;
use observation::TrackingHandle;

/// One sense's names for what it follows, for one observer: numbered by first notice (spec 0006, 3a.2).
pub(crate) struct Handles {
    known: BTreeMap<EntityId, TrackingHandle>,
    next: u64,
}
impl Handles {
    pub(crate) fn new() -> Self {
        Self {
            known: BTreeMap::new(),
            next: 0,
        }
    }
    /// This entity's handle, giving it the next one if it is new.
    pub(crate) fn of(&mut self, entity: EntityId) -> TrackingHandle // saturating_add on `next`
    {
    }
}
