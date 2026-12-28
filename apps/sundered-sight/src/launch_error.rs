use std::{error::Error, fmt};

use crate::FrontendName;

/// Why the arguments can't pick a frontend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchError {
    /// `--frontend` came last, with no name after it.
    MissingName,
    /// `--frontend` was given more than once.
    Repeated,
    /// `--frontend` named no frontend the binary has.
    Unknown(String),
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingName => write!(f, "--frontend needs a name: one of {}", known()),
            Self::Repeated => write!(f, "--frontend given more than once"),
            Self::Unknown(name) => {
                write!(f, "--frontend {name}: no such frontend; one of {}", known())
            }
        }
    }
}

impl Error for LaunchError {}

/// The names `--frontend` knows, for an error to list.
fn known() -> String {
    FrontendName::ALL.map(FrontendName::name).join(", ")
}
