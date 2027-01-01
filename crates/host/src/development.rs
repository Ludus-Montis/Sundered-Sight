// THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3 and 4):
// pushes come from hits then, and the trial's toggles go once its choices are made.
//! The development commands: pushes from each side of the character, and the trial's toggles.

use api::{Develop, Side, Update};
use game_sim::world::{EntityId, JumpStyle, Trial, World, WorldError};
use quantities::{motion::Impulse, spatial::Direction};

/// What the development commands use: how hard a push is, and the share of the walking speed
/// steering in the air gives when it is turned on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Development {
    /// A push's size, in newton-seconds.
    pub push: f64,
    /// Steering in the air, as a share of the walking speed, when turned on.
    pub steering: f64,
}

impl Default for Development {
    /// A push of 40 N·s, half a metre a second for 80 kg; steering at 0.3 of the walking speed.
    fn default() -> Self {
        Self {
            push: 40.0,
            steering: 0.3,
        }
    }
}

/// Carries out `command` on the creature `body` in `world`, as `development` says.
///
/// # Errors
/// - [`WorldError::UnknownEntity`] if `body` isn't a creature in `world`.
pub(crate) fn apply(
    world: &mut World,
    body: EntityId,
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

/// The development line for `body`'s trial in `world`, if it differs from what `reported`
/// last held; `reported` then holds it. `None` if it is unchanged or `body` isn't a creature.
pub(crate) fn report(
    world: &World,
    body: EntityId,
    reported: &mut Option<Trial>,
) -> Option<Update> {
    let trial = world.trial_of(body)?;
    if *reported == Some(trial) {
        return None;
    }
    *reported = Some(trial);
    Some(Update::Development(line(trial)))
}

/// How `trial` reads on screen, with the key that changes each part.
fn line(trial: Trial) -> String {
    let style = match trial.jump {
        JumpStyle::SetBeforeTakeOff => "set before take-off",
        JumpStyle::ReleaseCutsRise => "release cuts the rise",
        JumpStyle::Fixed => "fixed",
    };
    let on = |yes: bool| if yes { "on" } else { "off" };
    format!(
        "Jump: {style} [F5] · air steering {} [F6] · weighted {} [F7]",
        on(trial.air_steering > 0.0),
        on(trial.weighted)
    )
}
