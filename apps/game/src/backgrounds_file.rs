//! `backgrounds.json5`: the elements a character's background is made of, by category, and
//! the kinds each teaches (Decision 0130-5 point 4; spec 0130, 3b.3b settled point 3).

use serde::Deserialize;

use crate::{
    file_error::FileError,
    labelled,
    naming::{own, reference},
};

/// The file's shape: each category's elements by label. An unknown category is refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BackgroundsFile {
    #[serde(default, deserialize_with = "labelled::entries")]
    heritage: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    place_of_origin: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    species: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    upbringing: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    languages: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    age: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    profession: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    significant_events: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    training: Vec<(String, ElementFile)>,
    #[serde(default, deserialize_with = "labelled::entries")]
    faith: Vec<(String, ElementFile)>,
}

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

/// The elements `pack`'s `text` describes, in category order, then file order.
pub(crate) fn read(text: &str, pack: &str) -> Result<Vec<Element>, FileError> {
    let file: BackgroundsFile =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    let categories = [
        ("heritage", file.heritage),
        ("place_of_origin", file.place_of_origin),
        ("species", file.species),
        ("upbringing", file.upbringing),
        ("languages", file.languages),
        ("age", file.age),
        ("profession", file.profession),
        ("significant_events", file.significant_events),
        ("training", file.training),
        ("faith", file.faith),
    ];
    let mut elements = Vec::new();
    for (category, entries) in categories {
        for (label, element) in entries {
            elements.push(read_element(pack, category, &label, &element)?);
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
