//! `kinds.json5`: the kinds a character can know things as (Decision 0130-5; spec 0130,
//! 3b.3b settled point 2).

use form::{Property, SenseKind};
use perception::{Range, TaughtKind};
use serde::Deserialize;

use crate::{
    file_error::FileError,
    labelled,
    naming::{own, reference},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KindsFile {
    #[serde(deserialize_with = "labelled::entries")]
    kinds: Vec<(String, KindFile)>,
}

/// One kind: its word, its broader kind, and the ranges it allows every sense, each in its
/// property's own scale; `by_sense` gives one sense's where they differ.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KindFile {
    name: String,
    kind_of: Option<String>,
    hardness: Option<[f64; 2]>,
    roughness: Option<[f64; 2]>,
    coarseness: Option<[f64; 2]>,
    slipperiness: Option<[f64; 2]>,
    by_sense: Option<BySenseFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BySenseFile {
    sight: Option<SenseRangesFile>,
    touch: Option<SenseRangesFile>,
}

/// One sense's ranges, its unknown fields refused.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SenseRangesFile {
    hardness: Option<[f64; 2]>,
    roughness: Option<[f64; 2]>,
    coarseness: Option<[f64; 2]>,
    slipperiness: Option<[f64; 2]>,
}

/// The kinds `pack`'s `text` describes, under their full labels, each `kind_of` resolved to a
/// full label too. Whether a broader kind exists is checked once every pack is read.
pub(crate) fn read(text: &str, pack: &str) -> Result<Vec<TaughtKind>, FileError> {
    let file: KindsFile =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    file.kinds
        .into_iter()
        .map(|(label, kind)| taught(pack, &label, kind))
        .collect()
}

fn taught(pack: &str, label: &str, kind: KindFile) -> Result<TaughtKind, FileError> {
    let not_a_label = |what: &str| FileError::Invalid(format!("{label}: {what:?} isn't a label"));
    let full = own(pack, label).ok_or_else(|| not_a_label(label))?;
    let kind_of = match &kind.kind_of {
        Some(written) => Some(reference(pack, written).ok_or_else(|| not_a_label(written))?),
        None => None,
    };
    let every = [
        kind.hardness,
        kind.roughness,
        kind.coarseness,
        kind.slipperiness,
    ];
    Ok(TaughtKind {
        label: full,
        ranges: ranges_of(label, every)?,
        by_sense: by_sense(label, kind.by_sense.as_ref())?,
        name: kind.name,
        kind_of,
    })
}

/// The ranges a kind allows one sense, as `senses` gives them.
fn by_sense(
    label: &str,
    senses: Option<&BySenseFile>,
) -> Result<Vec<(SenseKind, Property, Range)>, FileError> {
    let Some(senses) = senses else {
        return Ok(Vec::new());
    };
    let mut ranges = Vec::new();
    for (sense, given) in [
        (SenseKind::Sight, &senses.sight),
        (SenseKind::Touch, &senses.touch),
    ] {
        let Some(given) = given else { continue };
        let given = [
            given.hardness,
            given.roughness,
            given.coarseness,
            given.slipperiness,
        ];
        let of_sense = ranges_of(label, given)?;
        ranges.extend(
            of_sense
                .into_iter()
                .map(|(property, range)| (sense, property, range)),
        );
    }
    Ok(ranges)
}

/// The ranges `given` in content's scales, hardness first, as fractions of each scale.
fn ranges_of(
    label: &str,
    given: [Option<[f64; 2]>; 4],
) -> Result<Vec<(Property, Range)>, FileError> {
    let properties = [
        (Property::Hardness, "hardness", 10.0),
        (Property::Roughness, "roughness", 1.0),
        (Property::Coarseness, "coarseness", 1.0),
        (Property::Slipperiness, "slipperiness", 1.0),
    ];
    let mut ranges = Vec::new();
    for ((property, name, scale), range) in properties.into_iter().zip(given) {
        let Some([from, to]) = range else { continue };
        let range = Range::new(from / scale, to / scale).ok_or_else(|| {
            FileError::Invalid(format!(
                "{label}: {name} [{from}, {to}] isn't a rising range from 0 to {scale}"
            ))
        })?;
        ranges.push((property, range));
    }
    Ok(ranges)
}
