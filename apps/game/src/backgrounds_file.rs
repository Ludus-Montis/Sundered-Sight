//! `backgrounds.json5`: the elements a character's background is made of, by category, and
//! the kinds each teaches (Decision 0130-5 point 4; spec 0130, 3b.3b settled point 3).

use serde::Deserialize;

use crate::{
    categories::{self, category},
    file_error::FileError,
    labelled,
    naming::{own, reference},
};

/// The file's shape: each category's elements by label, categories as `categories` lists
/// them. Read as pairs, so neither a category nor an element given twice is dropped.
#[derive(Deserialize)]
#[serde(transparent)]
struct BackgroundsFile(#[serde(deserialize_with = "labelled::entries")] Vec<(String, Elements)>);

/// One category's elements by label.
#[derive(Deserialize)]
#[serde(transparent)]
struct Elements(#[serde(deserialize_with = "labelled::entries")] Vec<(String, ElementFile)>);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ElementFile {
    teaches: Vec<String>,
}

/// One element: its category, its full label, and the full labels of the kinds it teaches.
pub(crate) struct Element {
    pub(crate) category: &'static str,
    pub(crate) label: String,
    pub(crate) teaches: Vec<String>,
}

/// The elements `pack`'s `text` describes, in file order.
pub(crate) fn read(text: &str, pack: &str) -> Result<Vec<Element>, FileError> {
    let BackgroundsFile(by_category) =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    let mut elements = Vec::new();
    for (name, Elements(entries)) in by_category {
        let (category, _) = category(&name).ok_or_else(|| {
            FileError::Invalid(format!(
                "{name:?} isn't a category; the categories are {}",
                categories::names()
            ))
        })?;
        for (label, element) in &entries {
            elements.push(read_element(pack, category, label, element)?);
        }
    }
    Ok(elements)
}

fn read_element(
    pack: &str,
    category: &'static str,
    label: &str,
    element: &ElementFile,
) -> Result<Element, FileError> {
    let not_a_label = |what: &str| FileError::Invalid(format!("{label}: {what:?} isn't a label"));
    let full = own(pack, label).ok_or_else(|| not_a_label(label))?;
    let teaches = element
        .teaches
        .iter()
        .map(|kind| reference(pack, kind).ok_or_else(|| not_a_label(kind)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Element {
        category,
        label: full,
        teaches,
    })
}
