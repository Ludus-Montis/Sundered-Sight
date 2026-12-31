//! `kinds.json5`: the kinds a character can know things as (Decision 0130-5; spec 0130,
//! 3b.3b settled point 2).

use std::collections::BTreeMap;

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

/// One kind: its word, its broader kind, and the ranges it allows every sense, each under its
/// property's name in that property's own scale; `by_sense` gives one sense's where they
/// differ. Every other key is taken as a property's name, and refused unless it is one.
#[derive(Deserialize)]
struct KindFile {
    name: String,
    kind_of: Option<String>,
    by_sense: Option<BySenseFile>,
    #[serde(flatten)]
    ranges: BTreeMap<String, [f64; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BySenseFile {
    sight: Option<BTreeMap<String, [f64; 2]>>,
    touch: Option<BTreeMap<String, [f64; 2]>>,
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
    Ok(TaughtKind {
        label: full,
        ranges: ranges_of(label, &kind.ranges)?,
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
        let of_sense = ranges_of(label, given)?;
        ranges.extend(
            of_sense
                .into_iter()
                .map(|(property, range)| (sense, property, range)),
        );
    }
    Ok(ranges)
}

/// The ranges `given` in content's scales, under each property's name, as fractions of each
/// scale, in [`Property`]'s order; a name that isn't a property's is refused as a parse error.
///
/// Cost: O(n · p) over n names given and p properties, both a handful, each name looked up
/// once; then a sort of the n ranges.
fn ranges_of(
    label: &str,
    given: &BTreeMap<String, [f64; 2]>,
) -> Result<Vec<(Property, Range)>, FileError> {
    let mut ranges = given
        .iter()
        .map(|(name, &[from, to])| {
            let property = Property::ALL
                .into_iter()
                .find(|&property| content_name(property).0 == name)
                // An unknown key, as serde refuses one in a struct: a parse error, as it was.
                .ok_or_else(|| {
                    FileError::Parse(format!("{label}: unknown field {name:?}, not a property"))
                })?;
            let (_, scale) = content_name(property);
            let range = Range::new(from / scale, to / scale).ok_or_else(|| {
                FileError::Invalid(format!(
                    "{label}: {name} [{from}, {to}] isn't a rising range from 0 to {scale}"
                ))
            })?;
            Ok((property, range))
        })
        .collect::<Result<Vec<_>, FileError>>()?;
    ranges.sort_by_key(|&(property, _)| property);
    Ok(ranges)
}

/// What content calls `property`, and the top of the scale content writes it in (Decision
/// 0169-1): the one place a property's content name lives.
fn content_name(property: Property) -> (&'static str, f64) {
    match property {
        Property::Hardness => ("hardness", 10.0),
        Property::Roughness => ("roughness", 1.0),
        Property::Coarseness => ("coarseness", 1.0),
        Property::Slipperiness => ("slipperiness", 1.0),
    }
}
