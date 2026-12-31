/// Perception's own number for a kind the character knows: stable while it is held, and
/// never a truth id (Decision 0130-5 point 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KindId(u64);

impl KindId {
    /// Kind number `id`, as perception gives them: in the order kinds are known.
    pub fn new(id: u64) -> Self {
        Self(id)
    }
}
