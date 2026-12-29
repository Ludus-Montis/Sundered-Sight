//! `materials.json5`: appearances and the materials that name them (Decisions 0094-1, 0109-1).

use game_sim::materials::{Appearance, Fraction, Hardness, MaterialEntry, SrgbColour, Texture};
use serde::Deserialize;

use crate::{
    file_error::FileError,
    labelled,
    naming::{own, reference},
};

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
    /// How hard it looks, on the hardness scale (Decision 0130-4).
    hardness: f64,
    roughness: f64,
    coarseness: f64,
    slipperiness: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialFile {
    hardness: f64,
    roughness: f64,
    coarseness: f64,
    slipperiness: f64,
    appearance: String,
}

/// One pack's appearances and materials, under their full labels (`pack:label`), its
/// materials' appearances resolved to full labels too. They join every other pack's in one
/// table, which refuses a repeated label (Decisions 0109-2, 0109-3).
pub(crate) struct PackMaterials {
    pub(crate) appearances: Vec<(String, Appearance)>,
    pub(crate) materials: Vec<(String, MaterialEntry)>,
}

/// The appearances and materials `pack`'s `text` describes.
pub(crate) fn read(text: &str, pack: &str) -> Result<PackMaterials, FileError> {
    let file: MaterialsFile =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    let appearances = file
        .appearances
        .into_iter()
        .map(|(label, entry)| appearance(pack, &label, &entry))
        .collect::<Result<Vec<_>, FileError>>()?;
    let materials = file
        .materials
        .into_iter()
        .map(|(label, entry)| material(pack, &label, &entry))
        .collect::<Result<Vec<_>, FileError>>()?;
    Ok(PackMaterials {
        appearances,
        materials,
    })
}

/// `pack`'s full label for its entry `label`, or an error saying it isn't a name.
fn full_label(pack: &str, label: &str) -> Result<String, FileError> {
    own(pack, label).ok_or_else(|| {
        FileError::Invalid(format!(
            "{label:?} isn't a label: lower-case words of letters and digits joined by single \
             underscores, starting with a letter"
        ))
    })
}

fn appearance(
    pack: &str,
    label: &str,
    entry: &AppearanceFile,
) -> Result<(String, Appearance), FileError> {
    let full = full_label(pack, label)?;
    let colour = colour(&entry.colour).ok_or_else(|| {
        FileError::Invalid(format!(
            "{label}: colour {:?} isn't \"#rrggbb\"",
            entry.colour
        ))
    })?;
    let feel = [entry.roughness, entry.coarseness, entry.slipperiness];
    Ok((
        full,
        Appearance {
            colour,
            hardness: hardness(label, entry.hardness)?,
            texture: texture(label, feel)?,
        },
    ))
}

fn material(
    pack: &str,
    label: &str,
    entry: &MaterialFile,
) -> Result<(String, MaterialEntry), FileError> {
    let full = full_label(pack, label)?;
    let feel = [entry.roughness, entry.coarseness, entry.slipperiness];
    let appearance = reference(pack, &entry.appearance).ok_or_else(|| {
        FileError::Invalid(format!(
            "{label}: appearance {:?} isn't a label",
            entry.appearance
        ))
    })?;
    Ok((
        full,
        MaterialEntry {
            hardness: hardness(label, entry.hardness)?,
            texture: texture(label, feel)?,
            appearance,
        },
    ))
}

/// Entry `label`'s hardness, or an error naming it.
fn hardness(label: &str, scale: f64) -> Result<Hardness, FileError> {
    Hardness::from_scale(scale)
        .map_err(|error| FileError::Invalid(format!("{label}: hardness {scale}: {error}")))
}

/// Entry `label`'s roughness, coarseness and slipperiness as a texture, or an error naming
/// the axis that isn't a fraction.
fn texture(
    label: &str,
    [roughness, coarseness, slipperiness]: [f64; 3],
) -> Result<Texture, FileError> {
    let axis = |name: &str, value: f64| {
        Fraction::new(value)
            .map_err(|error| FileError::Invalid(format!("{label}: {name} {value}: {error}")))
    };
    Ok(Texture {
        roughness: axis("roughness", roughness)?,
        coarseness: axis("coarseness", coarseness)?,
        slipperiness: axis("slipperiness", slipperiness)?,
    })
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
