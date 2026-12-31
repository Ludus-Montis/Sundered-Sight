//! `room.json5`: the terrain's spacing and fills, and the character's place and body
//! (Decision 0109-1).

use form::SenseKind;
use game_sim::{
    materials::Materials,
    terrain::{Terrain, TerrainError},
    world::{Acuity, Capsule, Physique, SenseAbility},
};
use quantities::{
    motion::{Force, Mass, Speed, TurnRate},
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use serde::Deserialize;
use std::{collections::BTreeMap, num::NonZeroU16};

use crate::{
    categories::{self, Count, category},
    file_error::FileError,
    labelled,
    naming::reference,
    sense_names::{by_sense, content_name},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomFile {
    spacing: f64,
    fills: Vec<FillFile>,
    character: CharacterFile,
}

/// One fill, in metres; a later fill overwrites what it covers.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FillFile {
    min: [f64; 3],
    max: [f64; 3],
    material: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterFile {
    spawn: [f64; 3],
    height: f64,
    step_height: f64,
    walking_speed: f64,
    radius: f64,
    /// Its mass in kilograms, above zero (spec 0184, 4.1 point 8).
    mass: f64,
    /// How hard its legs push, in newtons, not negative.
    strength: f64,
    /// How fast it turns, in turns a second, above zero (spec 0184, 4.1 point 7).
    turn_rate: f64,
    /// Its senses by name, each with its ability; a sense left out is one it lacks (Decision
    /// 0169-6).
    senses: BTreeMap<String, SenseAbilityFile>,
    /// Its background by category: none knows no kind (spec 0130, 3b.3b settled point 3).
    #[serde(default, deserialize_with = "labelled::entries")]
    background: Vec<(String, GivenFile)>,
}

/// What a character's background gives for one category: one element's label for a core
/// category, a list for an optional one (`categories`).
#[derive(Deserialize)]
#[serde(untagged)]
enum GivenFile {
    One(String),
    Many(Vec<String>),
}

/// One of the character's senses, as a `SenseAbility` (Decision 0018-2).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SenseAbilityFile {
    /// How many bands it tells apart: a whole number, at least 1 (Decision 0130-3).
    acuity: f64,
}

/// The room a file describes: its terrain, and where and as what the character starts.
pub(crate) struct Room {
    pub(crate) terrain: Terrain,
    pub(crate) spawn_point: WorldPosition,
    pub(crate) physique: Physique,
    /// The character's background: each element's category and full label.
    pub(crate) background: Vec<(&'static str, String)>,
}

/// The room `pack`'s `text` describes, its fills naming materials in `materials`: a bare
/// label is `pack`'s own, `other:label` another pack's (Decision 0109-3).
///
/// Cost: each fill as `Terrain::fill`; the room is read once, at start.
pub(crate) fn read(text: &str, pack: &str, materials: &Materials) -> Result<Room, FileError> {
    let file: RoomFile =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    let spacing = distance("spacing", file.spacing)?;
    let mut terrain = Terrain::new(spacing).map_err(|error| invalid("spacing", error))?;
    for (number, fill) in (1..).zip(&file.fills) {
        add(&mut terrain, number, fill, (pack, materials))?;
    }
    let character = &file.character;
    Ok(Room {
        terrain,
        background: background(pack, &character.background)?,
        spawn_point: position("the character's spawn", character.spawn)?,
        physique: physique(character)?,
    })
}

/// The character's body as `character` gives it: its capsule, how it walks and turns, and its
/// senses, each value checked.
fn physique(character: &CharacterFile) -> Result<Physique, FileError> {
    Ok(Physique {
        capsule: Capsule {
            height: distance("the character's height", character.height)?,
            radius: distance("the character's radius", character.radius)?,
            step_height: distance("the character's step height", character.step_height)?,
            mass: Mass::from_kilograms(character.mass)
                .map_err(|error| invalid("the character's mass", error))?,
        },
        walking_speed: Speed::from_metres_per_second(character.walking_speed)
            .map_err(|error| invalid("the character's walking speed", error))?,
        strength: Force::from_newtons(character.strength)
            .map_err(|error| invalid("the character's strength", error))?,
        turn_rate: TurnRate::from_turns_per_second(character.turn_rate)
            .map_err(|error| invalid("the character's turn rate", error))?,
        senses: abilities(by_sense("the character's senses", &character.senses)?)?,
    })
}

/// Fills `terrain` as fill `number` says.
fn add(
    terrain: &mut Terrain,
    number: usize,
    fill: &FillFile,
    (pack, materials): (&str, &Materials),
) -> Result<(), FileError> {
    let what = format!("fill {number}");
    let label = reference(pack, &fill.material).ok_or_else(|| {
        FileError::Invalid(format!(
            "{what}: material {:?} isn't a label",
            fill.material
        ))
    })?;
    let material = materials
        .material_named(&label)
        .ok_or_else(|| FileError::Invalid(format!("{what}: no material is labelled {label}")))?;
    let bounds = WorldBounds::new(position(&what, fill.min)?, position(&what, fill.max)?)
        .map_err(|error| invalid(&what, error))?;
    // Every variant named, so a new way for a fill to fail is a compile error here.
    terrain.fill(bounds, material).map_err(|error| match error {
        TerrainError::NoVolume => FileError::Invalid(format!("{what} has no volume")),
        TerrainError::ZeroSpacing | TerrainError::TooFine | TerrainError::OffGrid => {
            invalid(&what, error)
        }
    })
}

/// Each element `given` names, with its category, by its full label: one for a core category,
/// a list for an optional one, each category once.
fn background(
    pack: &str,
    given: &[(String, GivenFile)],
) -> Result<Vec<(&'static str, String)>, FileError> {
    let invalid = |what: String| FileError::Invalid(format!("the character's background: {what}"));
    let mut elements = Vec::new();
    for (at, (name, labels)) in given.iter().enumerate() {
        let (category, count) = category(name).ok_or_else(|| {
            invalid(format!(
                "{name:?} isn't a category; the categories are {}",
                categories::names()
            ))
        })?;
        if given.iter().take(at).any(|(earlier, _)| earlier == name) {
            return Err(invalid(format!("{category} is given twice")));
        }
        let labels = match (count, labels) {
            (Count::Core, GivenFile::One(label)) => std::slice::from_ref(label),
            (Count::Optional, GivenFile::Many(labels)) => labels.as_slice(),
            (Count::Core, GivenFile::Many(_)) => {
                return Err(invalid(format!("{category} names one element, not a list")));
            }
            (Count::Optional, GivenFile::One(_)) => {
                return Err(invalid(format!("{category} is a list of elements")));
            }
        };
        for label in labels {
            let full = reference(pack, label)
                .ok_or_else(|| invalid(format!("{category} {label:?} isn't a label")))?;
            elements.push((category, full));
        }
    }
    Ok(elements)
}

fn position(what: &str, [x, y, z]: [f64; 3]) -> Result<WorldPosition, FileError> {
    let coordinate = |metres| WorldCoordinate::from_metres(metres).map_err(|e| invalid(what, e));
    Ok(WorldPosition::new(
        coordinate(x)?,
        coordinate(y)?,
        coordinate(z)?,
    ))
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

fn distance(what: &str, metres: f64) -> Result<WorldDistance, FileError> {
    WorldDistance::from_metres(metres).map_err(|error| invalid(what, error))
}

/// `what` is invalid, for the reason `error` gives. The units' errors have no `Display` yet
/// (#66), so their debug form stands in.
fn invalid(what: &str, error: impl std::fmt::Debug) -> FileError {
    FileError::Invalid(format!("{what}: {error:?}"))
}
