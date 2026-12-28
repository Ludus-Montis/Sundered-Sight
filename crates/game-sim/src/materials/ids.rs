/// An appearance in a [`Materials`](super::Materials) table. Opaque: only a table issues
/// one, in its labels' order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AppearanceId(pub(super) u16);

/// A material in a [`Materials`](super::Materials) table, as terrain stores it. Opaque:
/// only a table issues one, in its labels' order, so the same content gives the same ids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MaterialId(pub(super) u16);
