use form::{Property, SenseKind};

use crate::Range;

/// A kind as content teaches it (Decision 0130-5 point 4): plain data, linked to its broader
/// kind by label. [`Knowledge`](crate::Knowledge) checks the links and keeps no label.
#[derive(Clone, Debug, PartialEq)]
pub struct TaughtKind {
    /// Its label, to link `kind_of` by.
    pub label: String,
    /// The character's word for it.
    pub name: String,
    /// The label of the kind it is a kind of, if any.
    pub kind_of: Option<String>,
    /// The ranges it allows, for every sense.
    pub ranges: Vec<(Property, Range)>,
    /// The ranges it allows for one sense, in place of `ranges`' for that property.
    pub by_sense: Vec<(SenseKind, Property, Range)>,
}
