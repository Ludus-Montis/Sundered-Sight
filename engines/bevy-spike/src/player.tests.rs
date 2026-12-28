use super::*;

#[test]
fn the_body_spawns_on_the_room_floor() {
    let mut world = game_sim::world::World::new(crate::room::dungeon_room());
    assert!(world.spawn_creature(spawn_point(), physique()).is_ok());
}
