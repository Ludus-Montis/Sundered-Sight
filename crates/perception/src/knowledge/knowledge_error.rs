use std::{error::Error, fmt};

/// Why kinds can't be known as taught.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KnowledgeError {
    /// Two kinds have this label.
    DuplicateLabel(String),
    /// `kind` is a kind of `broader`, which no kind is labelled.
    UnknownBroader {
        /// The kind that names it.
        kind: String,
        /// The label it names.
        broader: String,
    },
    /// This kind is, through its broader kinds, a kind of itself.
    Cycle(String),
    /// This kind has kinds under it, so it spans theirs, yet states a range of its own
    /// (Decision 0169-4).
    RangedCategory(String),
}

impl fmt::Display for KnowledgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateLabel(label) => write!(f, "two kinds are labelled {label}"),
            Self::UnknownBroader { kind, broader } => {
                write!(f, "{kind} is a kind of {broader}, which isn't a kind")
            }
            Self::Cycle(label) => {
                write!(f, "{label} is, through its broader kinds, a kind of itself")
            }
            Self::RangedCategory(label) => write!(
                f,
                "{label} has kinds under it, so it spans theirs and can state no range"
            ),
        }
    }
}

impl Error for KnowledgeError {}
