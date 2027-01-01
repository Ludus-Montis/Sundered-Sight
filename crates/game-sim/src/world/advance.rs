//! One tick of a creature's motion (spec 0184, 4.1): facing and the legs, then the move along
//! the ground or through the air, then what its body meets. `World::step` calls only
//! [`advance`]: the swap point for the movement model (spec 0004's seams).

use super::{Contacts, Creature, Motion, Terrain, airborne, body_contact, jumping, legs, movement};

/// One tick for `creature`: it turns towards where it means to go, its legs work on its
/// velocity, and it moves; then its contacts are what its body meets where it ends up.
pub(super) fn advance(terrain: &Terrain, creature: &mut Creature) {
    let towards = legs::intended(&creature.intent);
    let physique = &creature.physique;
    let before = creature.motion;
    let facing = towards.map_or(before.facing, |t| legs::turned(before.facing, t, physique));
    let velocity = if before.on_ground {
        legs::walked(before.velocity, towards, physique, creature.trial.weighted)
    } else {
        let steering = (creature.jump.takeoff, creature.trial.air_steering);
        legs::steered(before.velocity, towards, physique, steering)
    };
    let extent = physique.capsule.extent(creature.jump.tuck);
    let (position, velocity, on_ground, pressed) = if before.on_ground && velocity.z() <= 0.0 {
        let grounded = velocity.horizontal();
        let travel = grounded.displacement_in(legs::one_tick());
        let stride = movement::ground_stride(terrain, before.position, extent, travel);
        let into = stride.pressed.and_then(|p| p.into);
        let kept = legs::off_the_wall(grounded, into);
        (stride.position, kept, !stride.walked_off, stride.pressed)
    } else {
        let stride = airborne::air_stride(terrain, before.position, extent, velocity);
        (
            stride.position,
            stride.velocity,
            stride.landed,
            stride.pressed,
        )
    };
    creature.motion = Motion {
        position,
        velocity,
        on_ground,
        facing,
    };
    creature.contacts = Contacts {
        underfoot: body_contact::underfoot(terrain, position),
        pressed: pressed.map(|p| p.contact),
    };
    jumping::tick(terrain, creature);
}
