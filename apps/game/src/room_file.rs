//! `room.json5`: the terrain's spacing and fills, and the character's place and body
//! (Decision 0109-1).

use form::SenseKind;
use game_sim::{
    materials::Materials,
    terrain::{Terrain, TerrainError},
    world::SenseAbility,
};
use host::Development;
use quantities::spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition};
use serde::Deserialize;
use std::collections::BTreeMap;

use crate::{
    categories::{self, Count, category},
    character_file,
    file_error::FileError,
    labelled,
    naming::reference,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomFile {
    spacing: f64,
    fills: Vec<FillFile>,
    /// The dungeon's spaces by name, each with its starting point (spec 0184, 4.1 point 5).
    spaces: BTreeMap<String, [f64; 3]>,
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
pub(crate) struct CharacterFile {
    /// The space it starts in, by name.
    pub(crate) start: String,
    /// Its body: a preset of the pack's body plan, its height, mass and sliders (spec 0184,
    /// 4.2); everything it moves by comes from it.
    pub(crate) body: BodyFile,
    // THROWAWAY until 4.3's hits and the owner's choice of jump (spec 0184, 4.1 points 3, 4).
    /// Steering in the air when the trial turns it on, a share of the walking speed, 0 to 1.
    pub(crate) air_steering: f64,
    /// The development keys' push, in newton-seconds, not negative.
    pub(crate) push: f64,
    /// The trial it starts in (spec 0184, 4.1 point 13).
    pub(crate) trial: TrialFile,
    /// Its senses by name, each with its ability; a sense left out is one it lacks (Decision
    /// 0169-6).
    pub(crate) senses: BTreeMap<String, SenseAbilityFile>,
    /// Its background by category: none knows no kind (spec 0130, 3b.3b settled point 3).
    #[serde(default, deserialize_with = "labelled::entries")]
    background: Vec<(String, GivenFile)>,
}

/// A character's body as content gives it: a preset of the plan, built at a height in metres and
/// a mass in kilograms, with sliders by their snake-case names over the preset's.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BodyFile {
    pub(crate) preset: String,
    pub(crate) height: f64,
    pub(crate) mass: f64,
    #[serde(default)]
    pub(crate) sliders: BTreeMap<String, f64>,
}

/// What a character's background gives for one category: one element's label for a core
/// category, a list for an optional one (`categories`).
#[derive(Deserialize)]
#[serde(untagged)]
enum GivenFile {
    One(String),
    Many(Vec<String>),
}

// THROWAWAY until the owner chooses the jump (spec 0184, 4.1 points 3 and 13).
/// The trial the character starts in: its jump's style by name, whether it steers in the air
/// (at `air_steering`), and whether its walking is weighted.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TrialFile {
    pub(crate) jump: String,
    pub(crate) air_steering: bool,
    pub(crate) weighted: bool,
}

/// One of the character's senses, as a `SenseAbility` (Decision 0018-2).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SenseAbilityFile {
    /// How many bands it tells apart: a whole number, at least 1 (Decision 0130-3).
    pub(crate) acuity: f64,
}

/// The room a file describes: its terrain, and where and as what the character starts.
pub(crate) struct Room {
    pub(crate) terrain: Terrain,
    /// Each space's starting point, by name.
    pub(crate) spaces: BTreeMap<String, WorldPosition>,
    /// The space the character starts in: one of `spaces`.
    pub(crate) start: String,
    /// What the development commands use (THROWAWAY, spec 0184, 4.1 points 3 and 4).
    pub(crate) development: Development,
    /// The character's body, to build from the pack's plan, and its senses.
    pub(crate) body: BodyFile,
    pub(crate) senses: BTreeMap<SenseKind, SenseAbility>,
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
        spaces: spaces(&file.spaces, &character.start)?,
        start: character.start.clone(),
        development: character_file::development(character)?,
        body: character.body.clone(),
        senses: character_file::senses(character)?,
    })
}

/// Each space's starting point by name, checked, and `start` among them.
fn spaces(
    file: &BTreeMap<String, [f64; 3]>,
    start: &str,
) -> Result<BTreeMap<String, WorldPosition>, FileError> {
    let spaces = file
        .iter()
        .map(|(name, at)| Ok((name.clone(), position(&format!("space {name}"), *at)?)))
        .collect::<Result<BTreeMap<_, _>, FileError>>()?;
    if !spaces.contains_key(start) {
        return Err(FileError::Invalid(format!(
            "the character's start {start:?} names no space"
        )));
    }
    Ok(spaces)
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

pub(crate) fn distance(what: &str, metres: f64) -> Result<WorldDistance, FileError> {
    WorldDistance::from_metres(metres).map_err(|error| invalid(what, error))
}

/// `what` is invalid, for the reason `error` gives. The units' errors have no `Display` yet
/// (#66), so their debug form stands in.
pub(crate) fn invalid(what: &str, error: impl std::fmt::Debug) -> FileError {
    FileError::Invalid(format!("{what}: {error:?}"))
}
