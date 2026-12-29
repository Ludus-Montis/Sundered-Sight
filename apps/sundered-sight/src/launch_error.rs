use std::{error::Error, fmt};

use crate::FrontendName;

/// Why the arguments can't be read as a launch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchError {
    /// This flag came last, with no value after it.
    MissingValue(&'static str),
    /// This flag was given more than once.
    Repeated(&'static str),
    /// `--frontend` named no frontend the binary has.
    Unknown(String),
}

impl fmt::Display for LaunchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingValue(flag @ "--frontend") => {
                write!(f, "{flag} needs a name: one of {}", known())
            }
            Self::MissingValue(flag) => write!(f, "{flag} needs a value"),
            Self::Repeated(flag) => write!(f, "{flag} given more than once"),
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
