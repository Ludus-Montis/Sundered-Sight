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
        }
    }
}

impl Error for KnowledgeError {}
