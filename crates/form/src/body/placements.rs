use super::{PartId, Placement};

/// Where each part of a body is in a pose, by part.
#[derive(Debug, Clone, PartialEq)]
pub struct Placements(Vec<Placement>);

impl Placements {
    pub(super) fn new(placed: Vec<Placement>) -> Placements {
        Placements(placed)
    }

    /// Where `part` is; `None` if the body has no such part.
    pub fn get(&self, part: PartId) -> Option<Placement> {
        self.0.get(part.index()).copied()
    }

    /// Each part with where it is, in order.
    pub fn iter(&self) -> impl Iterator<Item = (PartId, Placement)> + '_ {
        self.0
            .iter()
            .enumerate()
            .map(|(index, &placement)| (PartId::new(index), placement))
    }
}
