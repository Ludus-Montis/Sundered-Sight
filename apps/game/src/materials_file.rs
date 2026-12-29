//! `materials.json5`: appearances and the materials that name them (Decisions 0094-1, 0109-1).

use game_sim::materials::{Appearance, Hardness, MaterialEntry, Materials, SrgbColour};
use serde::Deserialize;

use crate::{file_error::FileError, labelled};

/// The file's shape. Unknown fields are refused, so a material can't carry a colour of its
/// own (Decision 0094-1).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialsFile {
    #[serde(deserialize_with = "labelled::entries")]
    appearances: Vec<(String, AppearanceFile)>,
    #[serde(deserialize_with = "labelled::entries")]
    materials: Vec<(String, MaterialFile)>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AppearanceFile {
    colour: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialFile {
    hardness: f64,
    appearance: String,
}

/// The materials table `text` describes.
pub(crate) fn read(text: &str) -> Result<Materials, FileError> {
    let file: MaterialsFile =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    let appearances = file
        .appearances
        .into_iter()
        .map(|(label, entry)| appearance(label, &entry))
        .collect::<Result<Vec<_>, FileError>>()?;
    let materials = file
        .materials
        .into_iter()
        .map(|(label, entry)| material(label, entry))
        .collect::<Result<Vec<_>, FileError>>()?;
    Materials::new(appearances, materials).map_err(|error| FileError::Invalid(error.to_string()))
}

fn appearance(label: String, entry: &AppearanceFile) -> Result<(String, Appearance), FileError> {
    let colour = colour(&entry.colour).ok_or_else(|| {
        FileError::Invalid(format!(
            "{label}: colour {:?} isn't \"#rrggbb\"",
            entry.colour
        ))
    })?;
    Ok((label, Appearance { colour }))
}

fn material(label: String, entry: MaterialFile) -> Result<(String, MaterialEntry), FileError> {
    let hardness = Hardness::from_scale(entry.hardness).map_err(|error| {
        FileError::Invalid(format!("{label}: hardness {}: {error}", entry.hardness))
    })?;
    let appearance = entry.appearance;
    Ok((
        label,
        MaterialEntry {
            hardness,
            appearance,
        },
    ))
}

/// `"#rrggbb"` as a colour, or `None` if it isn't one.
fn colour(text: &str) -> Option<SrgbColour> {
    let hex = text.strip_prefix('#')?;
    // `from_str_radix` would take a sign, so check the digits first.
    if hex.len() != 6 || !hex.chars().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
    Some(SrgbColour {
        red: channel(0)?,
        green: channel(2)?,
        blue: channel(4)?,
    })
}

#[cfg(test)]
#[path = "materials_file.tests.rs"]
mod tests;
