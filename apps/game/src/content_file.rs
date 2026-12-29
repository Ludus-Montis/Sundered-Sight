//! Reading one content file, and naming it in any error it gives (Decision 0109-1).

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{ContentError, file_error::FileError};

/// Reads the file `name` in `dir` and makes it into a `T` with `make`, naming the file in
/// any error.
pub(crate) fn read<T>(
    dir: &Path,
    name: &str,
    make: impl FnOnce(&str) -> Result<T, FileError>,
) -> Result<T, ContentError> {
    let file = dir.join(name);
    match fs::read_to_string(&file) {
        Ok(text) => make(&text).map_err(|error| in_file(file, error)),
        Err(error) => Err(ContentError::Read { file, error }),
    }
}

/// As [`read`], but `None` if the file isn't there: a pack's file for a kind of content is
/// optional (Decision 0109-3). Tried, not checked first, so a file that is there but can't
/// be read is still an error, never taken for one that isn't.
pub(crate) fn read_if_present<T>(
    dir: &Path,
    name: &str,
    make: impl FnOnce(&str) -> Result<T, FileError>,
) -> Result<Option<T>, ContentError> {
    let file = dir.join(name);
    match fs::read_to_string(&file) {
        Ok(text) => make(&text).map(Some).map_err(|error| in_file(file, error)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(ContentError::Read { file, error }),
    }
}

fn in_file(file: PathBuf, error: FileError) -> ContentError {
    match error {
        FileError::Parse(message) => ContentError::Parse { file, message },
        FileError::Invalid(what) => ContentError::Invalid { file, what },
    }
}
