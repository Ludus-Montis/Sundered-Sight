//! The categories a character's background is made of (Decision 0130-5 point 4, #148): the one
//! list both `backgrounds.json5` and the room's `background` are read against.

/// How many elements of a category a character's background takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Count {
    /// Exactly one, named by its label. That every core category is given waits for #148.
    Core,
    /// Any number, as a list of labels.
    Optional,
}

/// Every category, core then optional, in the order elements are read.
const CATEGORIES: [(&str, Count); 10] = [
    ("heritage", Count::Core),
    ("place_of_origin", Count::Core),
    ("species", Count::Core),
    ("upbringing", Count::Core),
    ("languages", Count::Core),
    ("age", Count::Core),
    ("profession", Count::Optional),
    ("significant_events", Count::Optional),
    ("training", Count::Optional),
    ("faith", Count::Optional),
];

/// The category `name` is, as this list spells it, and how many elements it takes; `None` for
/// no category.
pub(crate) fn category(name: &str) -> Option<(&'static str, Count)> {
    CATEGORIES.into_iter().find(|(known, _)| *known == name)
}

/// Every category's name, for an error that lists them.
pub(crate) fn names() -> String {
    CATEGORIES.map(|(name, _)| name).join(", ")
}
