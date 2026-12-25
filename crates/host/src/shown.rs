mod ticked;

use std::collections::{BTreeMap, BTreeSet};

use view::BeliefId;

use ticked::Ticked;

/// What the frontend has been told, so `host` can say Add or Change, and each belief's last
/// two ticked locations, to blend between (Decision 0095-3).
#[derive(Default)]
pub(crate) struct Shown {
    sent: BTreeSet<BeliefId>,
    ticked: BTreeMap<BeliefId, Ticked>,
}

impl Shown {
    tick(&mut self, beliefs: impl Iterator<Item = Belief>) {
        
    }
}
