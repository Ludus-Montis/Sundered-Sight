/// Perception's own name for one thing the character believes in: stable while it is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BeliefId(u64);

impl BeliefId {
    /// Belief number `id`, as perception gives them: in the order beliefs are formed.
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}
