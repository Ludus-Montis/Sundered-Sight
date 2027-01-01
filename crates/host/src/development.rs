// THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3 and 4):
// pushes come from hits then, and the trial's toggles go once its choices are made.
//! The development commands: pushes from each side of the character, and the trial's toggles.

use api::{Develop, Side, Update};
use game_sim::world::{EntityId, JumpStyle, Trial, World, WorldError};
use quantities::{
    motion::Impulse,
    spatial::{Direction, WorldPosition},
};

/// What the development commands use: how hard a push is, the share of the walking speed
/// steering in the air gives when it is turned on, and the trial the character starts in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Development {
    /// A push's size, in newton-seconds.
    pub push: f64,
    /// Steering in the air, as a share of the walking speed, when turned on.
    pub steering: f64,
    /// The trial the character starts in (spec 0184, 4.1 point 13).
    pub trial: Trial,
}

impl Default for Development {
    /// A push of 200 N·s, 2.5 m/s for 80 kg; steering at 0.3 of the walking speed; the
    /// simulation's own default trial.
    fn default() -> Self {
        Self {
            push: 200.0,
            steering: 0.3,
            trial: Trial::default(),
        }
    }
}

/// Carries out `command` on the creature `body` in `world`, as `development` says; a reset
/// puts it back at `start`.
///
/// # Errors
/// - [`WorldError::UnknownEntity`] if `body` isn't a creature in `world`.
/// - [`WorldError::NoRoom`] if a reset finds no room at `start`.
pub(crate) fn apply(
    world: &mut World,
    (body, start): (EntityId, WorldPosition),
    development: Development,
    command: Develop,
) -> Result<(), WorldError> {
    let trial = world.trial_of(body).ok_or(WorldError::UnknownEntity)?;
    match command {
        Develop::Push(side) => {
            let facing = world
                .motion_of(body)
                .ok_or(WorldError::UnknownEntity)?
                .facing;
            world.push(
                body,
                Impulse::along(away_from(side, facing), development.push),
            )
        }
        Develop::CycleJumpStyle => world.set_trial(
            body,
            Trial {
                jump: next(trial.jump),
                ..trial
            },
        ),
        Develop::ToggleAirSteering => world.set_trial(
            body,
            Trial {
                air_steering: if trial.air_steering > 0.0 {
                    0.0
                } else {
                    development.steering
                },
                ..trial
            },
        ),
        Develop::Reset => world.reset_creature(body, start),
        Develop::ToggleWeighted => world.set_trial(
            body,
            Trial {
                weighted: !trial.weighted,
                ..trial
            },
        ),
    }
}

/// Which way a push from `side` moves a body facing `facing`: away from that side.
fn away_from(side: Side, facing: Direction) -> Direction {
    let (x, y) = (facing.x(), facing.y());
    let (to_x, to_y) = match side {
        Side::Front => (-x, -y),
        Side::Behind => (x, y),
        Side::Left => (y, -x),
        Side::Right => (-y, x),
    };
    Direction::from_components(to_x, to_y, 0.0).unwrap_or(facing)
}

/// The style of jump after `style`, round and round.
fn next(style: JumpStyle) -> JumpStyle {
    match style {
        JumpStyle::SetBeforeTakeOff => JumpStyle::ReleaseCutsRise,
        JumpStyle::ReleaseCutsRise => JumpStyle::Fixed,
        JumpStyle::Fixed => JumpStyle::SetBeforeTakeOff,
    }
}

/// What the development line shows: the trial, and the speed in tenths of a metre a second.
pub(crate) type Reported = (Trial, i64);

/// The development line for `body` in `world`, if what it shows differs from what `reported`
/// last held; `reported` then holds it. `None` if it is unchanged or `body` isn't a creature.
///
/// Cost: two lookups by id each call, O(log n); the line is worded, one small allocation,
/// only when the trial or the speed to a tenth changes.
pub(crate) fn report(
    world: &World,
    body: EntityId,
    reported: &mut Option<Reported>,
) -> Option<Update> {
    let trial = world.trial_of(body)?;
    let speed = world.motion_of(body)?.velocity.speed().metres_per_second();
    let now = (trial, tenths(speed));
    if *reported == Some(now) {
        return None;
    }
    *reported = Some(now);
    Some(Update::Development(line(now)))
}

/// `metres_per_second` in whole tenths, rounded; a speed too great to count is counted as the
/// most there is.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a speed in tenths is far inside i64; `as` saturates beyond it"
)]
fn tenths(metres_per_second: f64) -> i64 {
    (metres_per_second * 10.0).round() as i64
}

/// How `(trial, speed)` reads on screen, with the key that changes each part of the trial.
fn line((trial, speed): Reported) -> String {
    let style = match trial.jump {
        JumpStyle::SetBeforeTakeOff => "set before take-off",
        JumpStyle::ReleaseCutsRise => "release cuts the rise",
        JumpStyle::Fixed => "fixed",
    };
    let on = |yes: bool| if yes { "on" } else { "off" };
    format!(
        "Jump: {style} [F5] · air steering {} [F6] · weighted {} [F7] · speed {}.{} m/s",
        on(trial.air_steering > 0.0),
        on(trial.weighted),
        speed / 10,
        speed % 10
    )
}
