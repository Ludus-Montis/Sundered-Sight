//! One tick of a creature's motion (spec 0184, 4.1): facing and the legs, then the move along
//! the ground or through the air, then what its body meets. `World::step` calls only
//! [`advance`]: the swap point for the movement model (spec 0004's seams).

use super::{
    Contacts, Creature, Motion, Terrain, airborne, body_contact, body_contact::Pressing, jumping,
    legs, mantle, movement,
};
use crate::{motion::Velocity, spatial::WorldPosition};

/// One tick for `creature`: a climb under way takes it; otherwise it turns towards where it
/// means to go, its legs work on its velocity, and it moves, catching a ledge it meets in the
/// air (point 11); then its contacts are what its body meets where it ends up.
pub(super) fn advance(terrain: &Terrain, creature: &mut Creature) {
    if mantle::climb(creature) {
        return;
    }
    let towards = legs::intended(&creature.intent);
    let physique = &creature.physique;
    let before = creature.motion;
    // Facing turns to the look, if it was told one, else to the move (point 9).
    let aim = creature.look.or(towards);
    let facing = aim.map_or(before.facing, |t| legs::turned(before.facing, t, physique));
    let share = match (creature.look, towards) {
        (Some(_), Some(towards)) => legs::pace_share(facing, towards),
        _ => 1.0,
    };
    let velocity = if before.on_ground {
        let speed = if creature.running {
            physique.running_speed
        } else {
            physique.walking_speed
        };
        let walk = (towards, speed.metres_per_second() * share);
        legs::walked(before.velocity, walk, physique, creature.trial.weighted)
    } else {
        let steering = (creature.jump.takeoff, creature.trial.air_steering);
        legs::steered(before.velocity, towards, physique, steering)
    };
    let (position, velocity, on_ground, pressed) = moved(terrain, creature, before, velocity);
    creature.motion = Motion {
        position,
        velocity,
        on_ground,
        facing,
        mantling: false,
    };
    creature.contacts = Contacts {
        underfoot: body_contact::underfoot(terrain, position),
        pressed: pressed.map(|p| p.contact),
    };
    if let (false, Some(pressing)) = (on_ground, pressed) {
        mantle::catch(terrain, creature, pressing);
    }
    jumping::tick(terrain, creature);
}

/// Where one tick at `velocity` takes `creature` from `before`: along the ground, or through
/// the air; its velocity after, whether it is on the ground, and what its side pressed.
fn moved(
    terrain: &Terrain,
    creature: &Creature,
    before: Motion,
    velocity: Velocity,
) -> (WorldPosition, Velocity, bool, Option<Pressing>) {
    let extent = creature.physique.capsule.extent(creature.jump.tuck);
    if before.on_ground && velocity.z() <= 0.0 {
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
    }
}
