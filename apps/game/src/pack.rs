//! Finding the content's packs (Decision 0109-3): every folder under the content folder that
//! holds a `pack.json5`, named by it, in folder-name order.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::{ContentError, content_file::read, file_error::FileError, naming::is_name};

/// The manifest that makes a folder a pack.
pub(crate) const MANIFEST: &str = "pack.json5";

/// A pack: its name, the namespace of every label in it, and the folder its files are in.
pub(crate) struct Pack {
    pub(crate) name: String,
    pub(crate) dir: PathBuf,
}

/// The manifest's shape: a name, and nothing else yet. Unknown fields are refused, so a
/// field nobody reads can't drift (Decision 0109-3's premortem).
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestFile {
    name: String,
}

/// The packs under `content`, in folder-name order, so the same content gives the same ids.
///
/// Cost: one directory listing, one manifest read per pack, and a sort of the packs'
/// folders, O(p log p) in the packs, once at start.
///
/// # Errors
/// - [`ContentError::Read`] if `content` can't be listed, or a manifest can't be read.
/// - [`ContentError::Parse`] or [`ContentError::Invalid`] for a manifest that isn't one.
/// - [`ContentError::Invalid`] if no folder is a pack, or two packs share a name.
pub(crate) fn find(content: &Path) -> Result<Vec<Pack>, ContentError> {
    let folders = pack_folders(content)?;
    if folders.is_empty() {
        let what = format!("no pack: no folder here holds a {MANIFEST}");
        return Err(ContentError::Invalid {
            file: content.to_path_buf(),
            what,
        });
    }
    let mut named: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut packs = Vec::with_capacity(folders.len());
    for dir in folders {
        let name = read(&dir, MANIFEST, name_in)?;
        if let Some(first) = named.get(&name) {
            return Err(repeated(&name, first, &dir));
        }
        named.insert(name.clone(), dir.clone());
        packs.push(Pack { name, dir });
    }
    Ok(packs)
}

/// The folders directly under `content` that hold a manifest, sorted by path.
fn pack_folders(content: &Path) -> Result<Vec<PathBuf>, ContentError> {
    let listing_failed = |error| ContentError::Read {
        file: content.to_path_buf(),
        error,
    };
    let mut folders = Vec::new();
    for entry in fs::read_dir(content).map_err(listing_failed)? {
        let dir = entry.map_err(listing_failed)?.path();
        if dir.join(MANIFEST).is_file() {
            folders.push(dir);
        }
    }
    folders.sort();
    Ok(folders)
}

/// The pack name a manifest's `text` gives, if it is a name.
fn name_in(text: &str) -> Result<String, FileError> {
    let manifest: ManifestFile =
        json5::from_str(text).map_err(|error| FileError::Parse(error.to_string()))?;
    if !is_name(&manifest.name) {
        return Err(FileError::Invalid(format!(
            "pack name {:?} must be lower-case words of letters and digits joined by single \
             underscores, starting with a letter",
            manifest.name
        )));
    }
    Ok(manifest.name)
}

/// The error for a second pack, in `dir`, taking the name the pack in `first` has.
fn repeated(name: &str, first: &Path, dir: &Path) -> ContentError {
    ContentError::Invalid {
        file: dir.join(MANIFEST),
        what: format!(
            "pack {name} is already the pack in {}; each pack needs a name of its own",
            first.display()
        ),
    }
}
