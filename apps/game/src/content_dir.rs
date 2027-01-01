use std::path::{Path, PathBuf};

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

// THROWAWAY with the development line (spec 0184, 4.1 R13).
/// The build `BUILD.txt` names beside the `content` folder, as a release's zip holds it: its
/// first line, trimmed. `None` if there is no such file, as when run from the repository, or
/// it names nothing.
pub fn build_beside(content: &Path) -> Option<String> {
    let text = std::fs::read_to_string(content.parent()?.join(BUILD)).ok()?;
    let name = text.lines().next()?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// The build file's name.
const BUILD: &str = "BUILD.txt";
