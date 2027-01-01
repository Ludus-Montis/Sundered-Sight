//! What a creature's legs and its will do to its motion each tick (spec 0184, 4.1 points 7
//! and 8): facing turns towards the move it intends at its turn rate, and on the ground its
//! legs bring its velocity towards that move, by at most their strength over its mass.

use super::{
    Intent, Physique,
    tuning::{BACKWARD_SHARE, SIDEWAYS_SHARE},
};
use crate::{
    motion::Velocity,
    spatial::Direction,
    time::{SimDuration, TICKS_PER_SECOND},
};

/// A whole turn, in radians.
const TURN: f64 = std::f64::consts::TAU;
/// Below this, what is left of a turn is rounding: facing takes the move's way exactly.
const TURNED: f64 = 1e-12;

/// One tick, in seconds.
#[expect(
    clippy::cast_precision_loss,
    reason = "TICKS_PER_SECOND is a small whole number, exactly representable"
)]
pub(super) fn tick_seconds() -> f64 {
    1.0 / TICKS_PER_SECOND as f64
}

/// One tick, as a duration.
pub(super) fn one_tick() -> SimDuration {
    SimDuration::from_ticks(1)
}

/// The way along the ground `intent` means to go, if any: only the horizontal part of a move
/// moves a body that walks.
pub(super) fn intended(intent: &Intent) -> Option<Direction> {
    let Intent::Move(direction) = intent else {
        return None;
    };
    Direction::from_components(direction.x(), direction.y(), 0.0).ok()
}

/// `facing` turned towards `towards` by one tick at `physique`'s turn rate, or all the way if
/// less is left. Its trigonometry is `libm`'s, the same on every platform (Decision 0184-4).
pub(super) fn turned(facing: Direction, towards: Direction, physique: &Physique) -> Direction {
    let cross = facing.x() * towards.y() - facing.y() * towards.x();
    let dot = facing.x() * towards.x() + facing.y() * towards.y();
    let left = libm::atan2(cross, dot);
    let step = physique.turn_rate.turns_per_second() * TURN * tick_seconds();
    if left.abs() <= step + TURNED {
        return towards;
    }
    let by = step.copysign(left);
    let (sin, cos) = (libm::sin(by), libm::cos(by));
    Direction::from_components(
        facing.x() * cos - facing.y() * sin,
        facing.x() * sin + facing.y() * cos,
        0.0,
    )
    .unwrap_or(towards)
}

/// `velocity` after one tick of the legs on the ground: its horizontal part brought towards
/// walking along `towards` (or standing, with none) at `share` of the walking speed, by at
/// most strength over mass for a tick, or at once unweighted (the trial, point 3); its
/// vertical part kept.
pub(super) fn walked(
    velocity: Velocity,
    (towards, share): (Option<Direction>, f64),
    physique: &Physique,
    weighted: bool,
) -> Velocity {
    let pace = physique.walking_speed.metres_per_second() * share;
    let aim = towards.map_or((0.0, 0.0), |d| (d.x() * pace, d.y() * pace));
    let reach = if weighted {
        physique.strength.newtons() / physique.capsule.mass.kilograms() * tick_seconds()
    } else {
        f64::INFINITY
    };
    approached(velocity, aim, reach)
}

/// The share of its walking speed a body facing `facing` walks along `towards` at: whole
/// ahead, `SIDEWAYS_SHARE` across, `BACKWARD_SHARE` back, and between them by the angle's
/// cosine (point 9).
pub(super) fn pace_share(facing: Direction, towards: Direction) -> f64 {
    let ahead = facing.x() * towards.x() + facing.y() * towards.y();
    if ahead >= 0.0 {
        SIDEWAYS_SHARE + (1.0 - SIDEWAYS_SHARE) * ahead
    } else {
        SIDEWAYS_SHARE + (BACKWARD_SHARE - SIDEWAYS_SHARE) * -ahead
    }
}

// THROWAWAY until the owner chooses (spec 0184, 4.1 point 3): steering in the air.
/// `velocity` after one tick of steering in the air at `share` of the walking speed: its
/// horizontal part brought towards what it left the ground with plus that share along
/// `towards`, by `share` of its legs' strength over its mass. With no share, unchanged:
/// committed.
pub(super) fn steered(
    velocity: Velocity,
    towards: Option<Direction>,
    physique: &Physique,
    (takeoff, share): (Velocity, f64),
) -> Velocity {
    if share <= 0.0 {
        return velocity;
    }
    let pace = physique.walking_speed.metres_per_second() * share;
    let (dx, dy) = towards.map_or((0.0, 0.0), |d| (d.x() * pace, d.y() * pace));
    let reach =
        share * physique.strength.newtons() / physique.capsule.mass.kilograms() * tick_seconds();
    approached(velocity, (takeoff.x() + dx, takeoff.y() + dy), reach)
}

/// `velocity` with its horizontal part moved towards `aim` by at most `reach`, its vertical
/// part kept.
fn approached(velocity: Velocity, (aim_x, aim_y): (f64, f64), reach: f64) -> Velocity {
    let (dx, dy) = (aim_x - velocity.x(), aim_y - velocity.y());
    let gap = dx.hypot(dy);
    let share = if gap <= reach { 1.0 } else { reach / gap };
    Velocity::from_metres_per_second(
        velocity.x() + dx * share,
        velocity.y() + dy * share,
        velocity.z(),
    )
    .unwrap_or(velocity)
}

/// `velocity` without its part into a solid lying `into`, so a body against a wall neither
/// pushes into it nor trembles there.
pub(super) fn off_the_wall(velocity: Velocity, into: Option<Direction>) -> Velocity {
    let Some(into) = into else {
        return velocity;
    };
    let toward = (velocity.x() * into.x() + velocity.y() * into.y()).max(0.0);
    Velocity::from_metres_per_second(
        velocity.x() - toward * into.x(),
        velocity.y() - toward * into.y(),
        velocity.z(),
    )
    .unwrap_or(velocity)
}

#[cfg(test)]
#[path = "legs.tests.rs"]
mod tests;
