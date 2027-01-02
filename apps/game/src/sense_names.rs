//! What content calls each sense (Decision 0169-6): the one place a sense's content name lives,
//! and how content's maps keyed by sense name are read.

use std::collections::BTreeMap;

use form::SenseKind;

use crate::file_error::FileError;

/// What content calls `sense`.
pub(crate) fn content_name(sense: SenseKind) -> &'static str {
    match sense {
        SenseKind::Sight => "sight",
        SenseKind::Touch => "touch",
        SenseKind::Echolocation => "echolocation",
        SenseKind::Body => "body",
    }
}

/// `given`, keyed by sense in place of each sense's content name, for `what`; a name that
/// isn't a sense's is refused as a parse error, as an unknown field is.
///
/// Cost: O(n · s) over n names given and s senses, both a handful.
pub(crate) fn by_sense<N: AsRef<str>, T>(
    what: &str,
    given: impl IntoIterator<Item = (N, T)>,
) -> Result<BTreeMap<SenseKind, T>, FileError> {
    given
        .into_iter()
        .map(|(name, value)| {
            let name = name.as_ref();
            let sense = SenseKind::ALL
                .into_iter()
                .find(|&sense| content_name(sense) == name)
                .ok_or_else(|| {
                    FileError::Parse(format!("{what}: unknown field {name:?}, not a sense"))
                })?;
            Ok((sense, value))
        })
        .collect()
}
