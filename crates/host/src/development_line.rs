// THROWAWAY until the owner chooses the jump (spec 0184, 4.1 point 3; R13): the development
// line goes with the trial's toggles.
//! The development line: the build and where the character is, which way it faces and what
//! it was told, its trial and its speed, as rows of text for the frontend to show as they come.

use api::Update;
use game_sim::world::{EntityId, JumpStyle, Trial, World};
use quantities::spatial::Direction;

/// What the session was told to do, for the line: the last look and move.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Told {
    /// The last `Command::Face`, if any.
    pub(crate) look: Option<Direction>,
    /// The last `Command::Move`, or `None` since a `Command::Stop`.
    pub(crate) moving: Option<Direction>,
    /// The last `Command::Run`.
    pub(crate) running: bool,
}

/// What the line shows, rounded as it is shown, so it is sent again only when that changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Reported {
    trial: Trial,
    /// Tenths of a metre a second.
    speed: i64,
    /// The feet, in whole centimetres.
    at: [i64; 3],
    /// Whole compass degrees: 0 north, 90 east.
    facing: i64,
    look: Option<i64>,
    moving: Option<i64>,
    running: bool,
}

/// The development line for `body` in `world`, naming `build` if it is named, with what the
/// session was `told`, if what it shows differs from what `reported` last held; `reported`
/// then holds it. `None` if it is unchanged or `body` isn't a creature.
///
/// Cost: two lookups by id each call, O(log n); the line is worded, one small allocation,
/// when anything it shows changes, as rounded: each tick while the character moves.
pub(crate) fn report(
    world: &World,
    (body, build, told): (EntityId, Option<&str>, Told),
    reported: &mut Option<Reported>,
) -> Option<Update> {
    let motion = world.motion_of(body)?;
    let feet = motion.position;
    let now = Reported {
        trial: world.trial_of(body)?,
        speed: rounded(motion.velocity.speed().metres_per_second() * 10.0),
        at: [feet.x, feet.y, feet.z].map(|c| rounded(c.metres() * 100.0)),
        facing: compass(motion.facing),
        look: told.look.map(compass),
        moving: told.moving.map(compass),
        running: told.running,
    };
    if *reported == Some(now) {
        return None;
    }
    *reported = Some(now);
    Some(Update::Development(line(now, build)))
}

/// `value` rounded to a whole number; one too great to count is counted as the most there is.
#[expect(
    clippy::cast_possible_truncation,
    reason = "speeds in tenths and coordinates in centimetres are far inside i64; `as` \
              saturates beyond it"
)]
fn rounded(value: f64) -> i64 {
    value.round() as i64
}

/// `towards`'s bearing in whole degrees, clockwise from north (+y), 0 to 359. Its trigonometry
/// is `libm`'s, the same on every platform (Decision 0184-4).
fn compass(towards: Direction) -> i64 {
    rounded(libm::atan2(towards.x(), towards.y()).to_degrees()).rem_euclid(360)
}

/// `centimetres` as metres to two places.
fn metres(centimetres: i64) -> String {
    let sign = if centimetres < 0 { "-" } else { "" };
    let whole = centimetres.unsigned_abs();
    format!("{sign}{}.{:02}", whole / 100, whole % 100)
}

/// A bearing as shown, or `none`.
fn bearing(degrees: Option<i64>) -> String {
    degrees.map_or_else(|| "none".to_owned(), |degrees| format!("{degrees}°"))
}

/// How `now` reads on screen: the build and where the feet are; which way it faces and what it
/// was told; then the trial with the key that changes each part, and the speed.
fn line(now: Reported, build: Option<&str>) -> String {
    let trial = now.trial;
    let style = match trial.jump {
        JumpStyle::SetBeforeTakeOff => "set before take-off",
        JumpStyle::ReleaseCutsRise => "release cuts the rise",
        JumpStyle::Fixed => "fixed",
    };
    let on = |yes: bool| if yes { "on" } else { "off" };
    let [x, y, z] = now.at.map(metres);
    format!(
        "Build {} · at ({x}, {y}, {z})\nfacing {}° · look {} · moving {}{}\nJump: {style} [F5] · \
         air steering {} [F6] · weighted {} [F7] · speed {}.{} m/s",
        build.unwrap_or("local"),
        now.facing,
        bearing(now.look),
        bearing(now.moving),
        if now.running { " · running" } else { "" },
        on(trial.air_steering > 0.0),
        on(trial.weighted),
        now.speed / 10,
        now.speed % 10
    )
}
