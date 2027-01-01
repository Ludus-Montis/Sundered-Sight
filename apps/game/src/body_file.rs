//! The character's body and development settings in `room.json5`, checked (Decision 0109-1;
//! spec 0184, 4.1).

use form::SenseKind;
use game_sim::world::{
    Acuity, Capsule, JumpStyle, Physique, SenseAbility, Trial, tuning::CLEARANCE_MARGIN,
};
use host::Development;
use quantities::motion::{Force, Mass, Speed, TurnRate};
use std::{collections::BTreeMap, num::NonZeroU16};

use crate::{
    file_error::FileError,
    room_file::{CharacterFile, SenseAbilityFile, TrialFile, distance, invalid},
    sense_names::{by_sense, content_name},
};

// THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3 and 4).
/// What the development commands use, as `character` gives it, checked.
pub(crate) fn development(character: &CharacterFile) -> Result<Development, FileError> {
    let (push, steering) = (character.push, character.air_steering);
    if !(push.is_finite() && push >= 0.0) {
        return Err(FileError::Invalid(format!(
            "the character's push: {push} N·s isn't a push"
        )));
    }
    if !(0.0..=1.0).contains(&steering) {
        return Err(FileError::Invalid(format!(
            "the character's air steering: {steering} isn't a share from 0 to 1"
        )));
    }
    Ok(Development {
        push,
        steering,
        trial: trial(&character.trial, steering)?,
    })
}

/// The trial `file` gives, steering at `steering` when it steers.
fn trial(file: &TrialFile, steering: f64) -> Result<Trial, FileError> {
    let jump = match file.jump.as_str() {
        "set_before_take_off" => JumpStyle::SetBeforeTakeOff,
        "release_cuts_the_rise" => JumpStyle::ReleaseCutsRise,
        "fixed" => JumpStyle::Fixed,
        other => {
            return Err(FileError::Invalid(format!(
                "the character's jump: {other} isn't set_before_take_off, \
                 release_cuts_the_rise or fixed"
            )));
        }
    };
    Ok(Trial {
        jump,
        air_steering: if file.air_steering { steering } else { 0.0 },
        weighted: file.weighted,
    })
}

/// The character's body as `character` gives it: its capsule, how it walks and turns, and its
/// senses, each value checked.
pub(crate) fn physique(character: &CharacterFile) -> Result<Physique, FileError> {
    strong_enough(body(character)?)
}

/// `physique`, if its full jump lifts its feet the margin above its step height (spec 0184, 4.1
/// point 10): a weaker body couldn't jump onto a step it walks up.
fn strong_enough(physique: Physique) -> Result<Physique, FileError> {
    let clears = physique.jump_clearance().metres();
    let needs = CLEARANCE_MARGIN * physique.capsule.step_height().metres();
    if clears < needs {
        return Err(FileError::Invalid(format!(
            "the character's strength: {} N lifts its feet {clears:.2} m in a full jump, short of \
             {needs:.2} m, {CLEARANCE_MARGIN} times its step height",
            physique.strength.newtons()
        )));
    }
    Ok(physique)
}

/// Each value of the character's body, checked on its own.
fn body(character: &CharacterFile) -> Result<Physique, FileError> {
    Ok(Physique {
        capsule: Capsule {
            height: distance("the character's height", character.height)?,
            radius: distance("the character's radius", character.radius)?,
            mass: Mass::from_kilograms(character.mass)
                .map_err(|error| invalid("the character's mass", error))?,
        },
        walking_speed: Speed::from_metres_per_second(character.walking_speed)
            .map_err(|error| invalid("the character's walking speed", error))?,
        running_speed: running_speed(character)?,
        strength: Force::from_newtons(character.strength)
            .map_err(|error| invalid("the character's strength", error))?,
        turn_rate: TurnRate::from_turns_per_second(character.turn_rate)
            .map_err(|error| invalid("the character's turn rate", error))?,
        senses: abilities(by_sense("the character's senses", &character.senses)?)?,
    })
}

/// The character's ability in each sense `given`.
fn abilities(
    given: BTreeMap<SenseKind, &SenseAbilityFile>,
) -> Result<BTreeMap<SenseKind, SenseAbility>, FileError> {
    given
        .into_iter()
        .map(|(sense, file)| {
            let what = format!("the character's {} acuity", content_name(sense));
            Ok((
                sense,
                SenseAbility {
                    acuity: acuity(&what, file.acuity)?,
                },
            ))
        })
        .collect()
}

/// An acuity of `bands` bands, if `bands` is a whole number from 1 to 65,535.
fn acuity(what: &str, bands: f64) -> Result<Acuity, FileError> {
    let refused = || {
        FileError::Invalid(format!(
            "{what}: {bands} isn't a whole number of bands from 1 to {}",
            u16::MAX
        ))
    };
    if bands.fract() != 0.0 || !(1.0..=f64::from(u16::MAX)).contains(&bands) {
        return Err(refused());
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a whole number from 1 to u16::MAX, checked above"
    )]
    let whole = bands as u16;
    NonZeroU16::new(whole).map(Acuity::new).ok_or_else(refused)
}

/// The character's running speed, if it is a speed no slower than its walk (spec 0184, 4.1
/// point 14).
fn running_speed(character: &CharacterFile) -> Result<Speed, FileError> {
    let (run, walk) = (character.running_speed, character.walking_speed);
    if run < walk {
        return Err(FileError::Invalid(format!(
            "the character's running speed: {run} m/s is slower than its walk, {walk} m/s"
        )));
    }
    Speed::from_metres_per_second(run)
        .map_err(|error| invalid("the character's running speed", error))
}
