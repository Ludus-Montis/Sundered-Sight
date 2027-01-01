/// A part's place in its body, counted from the root, parents before children.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartId(usize);

impl PartId {
    /// The part at `index` in its body's list.
    pub const fn new(index: usize) -> PartId {
        PartId(index)
    }

    /// Where the part is in its body's list.
    pub const fn index(self) -> usize {
        self.0
    }
}
