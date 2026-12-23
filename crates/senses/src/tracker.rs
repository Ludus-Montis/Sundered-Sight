use std::collections::BTreeMap;

use game_sim::world::EntityId;
use observation::PresenceNumber;

/// One sense's names for what it follows, for one observer: numbered by first notice
/// (spec 0006, 3a.2; Decision 0086-2).
pub(crate) struct Tracker {
    known: BTreeMap<EntityId, PresenceNumber>,
    next: u64,
}

impl Tracker {
    /// A tracker that has noticed nothing yet.
    pub(crate) fn new() -> Self {
        Self {
            known: BTreeMap::new(),
            next: 0,
        }
    }

    /// This entity's presence number, giving it the next one if it is new.
    ///
    /// After `u64::MAX` presence numbers, later entities share the last one: a known limit,
    /// far beyond any game.
    pub(crate) fn number_for(&mut self, entity_id: EntityId) -> PresenceNumber {
        *self.known.entry(entity_id).or_insert_with(|| {
            let number = PresenceNumber::new(self.next);
            self.next = self.next.saturating_add(1);
            number
        })
    }
}
