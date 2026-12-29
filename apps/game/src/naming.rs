//! How content names things (Decision 0109-3): a pack's name is its namespace, and an
//! entry's full label is `pack::label`. Inside a pack's files a bare label means the pack's
//! own entry; another pack's is written in full.

/// What separates a pack's name from a label.
const SEPARATOR: &str = "::";

/// Whether `name` can name a pack: lower-case letters, digits and `_`, at least one.
pub(crate) fn is_pack_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The full label of an entry that `pack` defines as `label`, or `None` if `label` isn't an
/// entry's own label: empty, or holding the separator, which only a reference may.
pub(crate) fn own(pack: &str, label: &str) -> Option<String> {
    if label.is_empty() || label.contains(SEPARATOR) {
        return None;
    }
    Some(format!("{pack}{SEPARATOR}{label}"))
}

/// The full label a reference in `pack`'s files means: a bare label is `pack`'s own entry,
/// and `other::label` is kept as written. `None` if it is neither: an empty part, a pack
/// name that can't be one, or more than one separator.
pub(crate) fn reference(pack: &str, written: &str) -> Option<String> {
    match written.split_once(SEPARATOR) {
        None => own(pack, written),
        Some((other, label)) if is_pack_name(other) => own(other, label),
        Some(_) => None,
    }
}

/// The pack a full label belongs to, so an error can name that pack's file.
pub(crate) fn pack_of(full: &str) -> Option<&str> {
    full.split_once(SEPARATOR).map(|(pack, _)| pack)
}

#[cfg(test)]
#[path = "naming.tests.rs"]
mod tests;
