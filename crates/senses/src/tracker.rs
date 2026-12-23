use std::collections::BTreeMap;

use game_sim::world::EntityId;
use observation::PresenceNumber;

/// One sense's names for what it follows, for one observer: numbered by first notice (spec 0006, 3a.2).
pub(crate) struct Tracker {
    known: BTreeMap<EntityId, PresenceNumber>,
    next: u64,
}
impl Tracker {
    pub(crate) fn new() -> Self {
        Self {
            known: BTreeMap::new(),
            next: 0,
        }
    }
    /// This entity's presence number, giving it the next one if it is new.
    pub(crate) fn number_for(&mut self, entity: EntityId) -> PresenceNumber // saturating_add on `next`
    {
    }
}
