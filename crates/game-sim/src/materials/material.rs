use super::{AppearanceId, Hardness};

/// What a material is: its true properties, and how it looks (Decision 0094-1). It holds no
/// visual property of its own: those belong to its appearance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// How hard it is.
    pub hardness: Hardness,
    /// The appearance it shares with every material that looks like it.
    pub appearance: AppearanceId,
}

/// A material as content gives it, before its table resolves its appearance's label.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialEntry {
    /// How hard it is.
    pub hardness: Hardness,
    /// The label of the appearance it has.
    pub appearance: String,
}
