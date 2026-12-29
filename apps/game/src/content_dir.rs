use std::path::PathBuf;

/// The folder the game reads its content from (Decision 0109-1): `given`, if the command
/// line named one; else `content/` beside `executable`, if it is there, as in a release's
/// zip; else `content/` in the working directory, as when run from the repository.
pub fn content_dir(given: Option<PathBuf>, executable: Option<PathBuf>) -> PathBuf {
    if let Some(given) = given {
        return given;
    }
    executable
        .and_then(|executable| executable.parent().map(|folder| folder.join(CONTENT)))
        .filter(|beside| beside.is_dir())
        .unwrap_or_else(|| PathBuf::from(CONTENT))
}

/// The content folder's name.
const CONTENT: &str = "content";
