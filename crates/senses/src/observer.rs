use game_sim::world::EntityId;
use observation::ObserverId;

/// The observer an entity is when it perceives.
pub fn observer_of(entity: EntityId) -> ObserverId {
    ObserverId::new(entity.number())
}
