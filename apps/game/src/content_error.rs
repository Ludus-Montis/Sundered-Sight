use std::{error::Error, fmt, io, path::PathBuf};

/// Why the game's content couldn't be loaded (Decision 0109-1). Each names the file.
#[derive(Debug)]
pub enum ContentError {
    /// The file couldn't be read.
    Read {
        /// The file.
        file: PathBuf,
        /// Why.
        error: io::Error,
    },
    /// The file isn't JSON5 of the expected shape.
    Parse {
        /// The file.
        file: PathBuf,
        /// What the parser said.
        message: String,
    },
    /// A value or reference in the file isn't valid.
    Invalid {
        /// The file.
        file: PathBuf,
        /// What is wrong, naming the entry.
        what: String,
    },
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { file, error } => write!(f, "{}: can't be read: {error}", file.display()),
            Self::Parse { file, message } => write!(f, "{}: {message}", file.display()),
            Self::Invalid { file, what } => write!(f, "{}: {what}", file.display()),
        }
    }
}

impl Error for ContentError {
    /// The file system's error, when the file couldn't be read.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Read { error, .. } => Some(error),
            Self::Parse { .. } | Self::Invalid { .. } => None,
        }
    }
}
