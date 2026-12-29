use std::{error::Error, fmt};

/// Why a [`Materials`](super::Materials) table can't be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaterialsError {
    /// Two appearances, or two materials, have this label.
    DuplicateLabel(String),
    /// A material names an appearance the table doesn't have.
    UnknownAppearance {
        /// The material's label.
        material: String,
        /// The appearance it named.
        appearance: String,
    },
    /// More entries of one kind than an id can number (65,535).
    TooMany,
}

impl fmt::Display for MaterialsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateLabel(label) => write!(f, "{label} is listed more than once"),
            Self::UnknownAppearance {
                material,
                appearance,
            } => write!(
                f,
                "{material} looks like {appearance}, which isn't an appearance"
            ),
            Self::TooMany => f.write_str("more than 65,535 entries of one kind"),
        }
    }
}

impl Error for MaterialsError {}
