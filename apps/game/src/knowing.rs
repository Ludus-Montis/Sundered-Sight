//! What the character knows at the start: the kinds its background's elements teach
//! (Decision 0130-5 point 4; spec 0130, 3b.3b settled points 2 and 3).

use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use perception::{Knowledge, TaughtKind};

use crate::{
    ContentError,
    backgrounds_file::{self, Element},
    content_file::read_if_present,
    kinds_file,
    pack::Pack,
};

/// A pack's kinds file; any pack may have one.
const KINDS: &str = "kinds.json5";
/// A pack's backgrounds file; any pack may have one.
const BACKGROUNDS: &str = "backgrounds.json5";

/// The kinds every pack gives, with the backgrounds file of each element and kinds file of
/// each kind, to name in an error.
struct Taught {
    kinds: Vec<(PathBuf, TaughtKind)>,
    elements: Vec<(PathBuf, Element)>,
}

/// What a character whose background is `background` (each element's category and full
/// label, given in `room`) knows: every kind its elements teach, and each one's broader kinds.
///
/// Cost: each pack's two files read once; checking links is O(k · (k + e)) in k kinds and e
/// elements, a handful, once at start.
pub(crate) fn knowledge(
    packs: &[Pack],
    dir: &Path,
    background: &[(&str, String)],
    room: &Path,
) -> Result<Knowledge, ContentError> {
    let taught = read_all(packs)?;
    taught.check_links()?;
    let mut known = BTreeSet::new();
    for (category, label) in background {
        let element = taught
            .elements
            .iter()
            .find(|(_, element)| element.category == *category && element.label == *label)
            .ok_or_else(|| ContentError::Invalid {
                file: room.to_path_buf(),
                what: format!("no {category} element is labelled {label}"),
            })?;
        known.extend(element.1.teaches.iter().cloned());
    }
    let kinds = taught.with_broader(known);
    Knowledge::new(kinds).map_err(|error| ContentError::Invalid {
        file: dir.to_path_buf(),
        what: error.to_string(),
    })
}

/// Every pack's kinds and background elements.
fn read_all(packs: &[Pack]) -> Result<Taught, ContentError> {
    let mut taught = Taught {
        kinds: Vec::new(),
        elements: Vec::new(),
    };
    for pack in packs {
        let read_kinds = |text: &str| kinds_file::read(text, &pack.name);
        let found = read_if_present(&pack.dir, KINDS, read_kinds)?.unwrap_or_default();
        let file = pack.dir.join(KINDS);
        taught
            .kinds
            .extend(found.into_iter().map(|kind| (file.clone(), kind)));
        let read_elements = |text: &str| backgrounds_file::read(text, &pack.name);
        let found = read_if_present(&pack.dir, BACKGROUNDS, read_elements)?.unwrap_or_default();
        let file = pack.dir.join(BACKGROUNDS);
        taught
            .elements
            .extend(found.into_iter().map(|element| (file.clone(), element)));
    }
    Ok(taught)
}

impl Taught {
    /// Whether a kind is labelled `label`.
    fn has(&self, label: &str) -> bool {
        self.kinds.iter().any(|(_, kind)| kind.label == label)
    }

    /// Checks no kind's label is given twice, and every `kind_of` and every kind an element
    /// teaches names a kind.
    ///
    /// Cost: O(k²) in k kinds to find a label given twice, and O(k · (k + e)) for the links;
    /// once at start, over a handful.
    fn check_links(&self) -> Result<(), ContentError> {
        for (at, (file, kind)) in self.kinds.iter().enumerate() {
            if self
                .kinds
                .iter()
                .take(at)
                .any(|(_, earlier)| earlier.label == kind.label)
            {
                return Err(ContentError::Invalid {
                    file: file.clone(),
                    what: format!("{} is given twice", kind.label),
                });
            }
            if let Some(broader) = kind.kind_of.as_ref().filter(|broader| !self.has(broader)) {
                return Err(ContentError::Invalid {
                    file: file.clone(),
                    what: format!("{} is a kind of {broader}, which no kind is", kind.label),
                });
            }
        }
        for (file, element) in &self.elements {
            if let Some(kind) = element.teaches.iter().find(|kind| !self.has(kind)) {
                return Err(ContentError::Invalid {
                    file: file.clone(),
                    what: format!("{} teaches {kind}, which no kind is", element.label),
                });
            }
        }
        Ok(())
    }

    /// The kinds labelled in `known` and every kind they are kinds of, in the order given.
    fn with_broader(self, mut known: BTreeSet<String>) -> Vec<TaughtKind> {
        // Each round adds the broader kinds of those known, until a round adds none; at most
        // as many rounds as kinds, so a cycle is left for `Knowledge` to refuse.
        for _ in 0..self.kinds.len() {
            let broader = self
                .kinds
                .iter()
                .filter(|(_, kind)| known.contains(&kind.label))
                .filter_map(|(_, kind)| kind.kind_of.clone())
                .filter(|broader| !known.contains(broader))
                .collect::<Vec<_>>();
            if broader.is_empty() {
                break;
            }
            known.extend(broader);
        }
        self.kinds
            .into_iter()
            .map(|(_, kind)| kind)
            .filter(|kind| known.contains(&kind.label))
            .collect()
    }
}
