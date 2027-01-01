//! The character's body and development settings in `room.json5`, checked (Decision 0109-1;
//! spec 0184, 4.1).

use anatomy::Body;
use body_file::BodyPlan;
use form::SenseKind;
use game_sim::world::{Acuity, JumpStyle, SenseAbility, Trial};
use host::Development;
use quantities::motion::Mass;
use std::{collections::BTreeMap, num::NonZeroU16};

use crate::{
    file_error::FileError,
    room_file::{BodyFile, CharacterFile, SenseAbilityFile, TrialFile, distance, invalid},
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

/// The character's senses, each with its ability, as `character` gives them.
pub(crate) fn senses(
    character: &CharacterFile,
) -> Result<BTreeMap<SenseKind, SenseAbility>, FileError> {
    abilities(by_sense("the character's senses", &character.senses)?)
}

/// The character's body, built from `plan` as `file` says: its preset, height, mass and sliders,
/// each checked and a slider refused by its name. A body too weak to jump its own step loads:
/// it moves less freely (spec 0184, 4.1 point 10).
pub(crate) fn body(plan: &BodyPlan, file: &BodyFile) -> Result<Body, FileError> {
    let height = distance("the character's height", file.height)?;
    let mass =
        Mass::from_kilograms(file.mass).map_err(|error| invalid("the character's mass", error))?;
    let sliders = file
        .sliders
        .iter()
        .map(|(name, &value)| {
            body_file::slider_named(name)
                .map(|slider| (slider, value))
                .ok_or_else(|| {
                    FileError::Invalid(format!("the character's sliders: {name} isn't a slider"))
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    plan.build(&file.preset, height, mass, &sliders)
        .map_err(|error| FileError::Invalid(format!("the character's body: {error}")))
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
