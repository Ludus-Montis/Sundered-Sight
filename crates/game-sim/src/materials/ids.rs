use std::num::NonZeroU16;

/// An appearance in a [`Materials`](super::Materials) table. Opaque: only a table issues
/// one, in its labels' order, and it lasts one run (Decision 0109-2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppearanceId(pub(super) NonZeroU16);

/// A material in a [`Materials`](super::Materials) table, as terrain stores it. Opaque:
/// only a table issues one, in its labels' order, so the same content gives the same ids;
/// it lasts one run (Decision 0109-2). Never zero, so a sample's `Option<MaterialId>` is
/// two bytes, not four.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaterialId(pub(super) NonZeroU16);

/// The number for the entry at `index` in label order: one more, as ids start at 1. `None`
/// past the last number an id can hold.
pub(super) fn number(index: usize) -> Option<NonZeroU16> {
    u16::try_from(index.checked_add(1)?)
        .ok()
        .and_then(NonZeroU16::new)
}

/// Where the entry numbered `number` sits in label order.
pub(super) fn index(number: NonZeroU16) -> usize {
    usize::from(number.get() - 1)
}

#[cfg(test)]
#[path = "ids.tests.rs"]
mod tests;
