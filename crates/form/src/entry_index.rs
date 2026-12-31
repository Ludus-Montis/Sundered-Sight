/// An entry of a volume's [`Palette`](crate::Palette): what a sense made out at a sample,
/// two bytes, so a sample stays small (Decision 0110-1). Only a palette issues one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntryIndex(pub(crate) u16);

impl EntryIndex {
    /// Entry 0, in every palette: nothing made out.
    pub const NOTHING: EntryIndex = EntryIndex(0);
}
