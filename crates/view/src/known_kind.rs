use form::Feature;

use crate::KindId;

/// A kind the character knows, as a reading names it (spec 0130, 3b.3b settled point 7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnownKind {
    /// Which kind.
    pub id: KindId,
    /// The character's word for it; `None` for a kind touch taught, until it is named.
    pub name: Option<String>,
    /// What set a learned kind apart when it was learned: the features felt that the kind
    /// expected didn't allow. Empty for a kind from the background.
    pub apart: Vec<Feature>,
}
