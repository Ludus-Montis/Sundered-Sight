//! How content names things (Decision 0109-3): a pack's name is its namespace, and an
//! entry's full label is `pack:label`. Inside a pack's files a bare label means the pack's
//! own entry; another pack's is written in full. Pack names and labels follow one rule.

/// What separates a pack's name from a label: one colon, as in `minecraft:stone`.
const SEPARATOR: char = ':';

/// What joins the words of a name: `light_stone`.
const JOIN: char = '_';

/// Whether `name` can name a pack or an entry: lower-case words of letters and digits,
/// joined by single underscores, starting with a letter. So `light_stone` and `pack_2`, but
/// not `_`, `_stone`, `stone_`, `light__stone`, `light-stone`, `Stone` or `2pack`.
///
/// As a pattern, `^[a-z][a-z0-9]*(_[a-z0-9]+)*$`; checked by splitting on `_` instead, so
/// it needs no regex crate, allocates nothing and reads each character once.
pub(crate) fn is_name(name: &str) -> bool {
    let starts_with_a_letter = name.chars().next().is_some_and(|c| c.is_ascii_lowercase());
    starts_with_a_letter
        && name.split(JOIN).all(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// The full label of an entry that `pack` defines as `label`, or `None` if `label` isn't a
/// name.
pub(crate) fn own(pack: &str, label: &str) -> Option<String> {
    is_name(label).then(|| format!("{pack}{SEPARATOR}{label}"))
}

/// The full label a reference in `pack`'s files means: a bare label is `pack`'s own entry,
/// and `other:label` is kept as written. `None` if either part isn't a name, or there is
/// more than one separator.
pub(crate) fn reference(pack: &str, written: &str) -> Option<String> {
    match written.split_once(SEPARATOR) {
        None => own(pack, written),
        Some((other, label)) if is_name(other) => own(other, label),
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
