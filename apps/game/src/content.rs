use std::{
    fs,
    path::{Path, PathBuf},
};

use game_sim::{
    materials::{Materials, MaterialsError},
    world::{Physique, World},
};
use quantities::spatial::WorldPosition;

use crate::{
    ContentError,
    file_error::FileError,
    materials_file,
    naming::pack_of,
    pack::{self, Pack},
    room_file::{self, Room},
};

/// A pack's materials file; any pack may have one.
const MATERIALS: &str = "materials.json5";
/// A pack's room file; exactly one pack has one.
const ROOM: &str = "room.json5";

/// The game's content, read and checked (Decision 0109-1): the world it is played in, and
/// where and as what the character starts.
pub struct Content {
    world: World,
    spawn_point: WorldPosition,
    physique: Physique,
}

/// [`Content`]'s parts, moved out to build a session from.
pub struct ContentParts {
    /// The room's terrain, made of the content's materials.
    pub world: World,
    /// Where the character starts.
    pub spawn_point: WorldPosition,
    /// The character's body.
    pub physique: Physique,
}

impl Content {
    /// Reads the packs under `dir` (Decision 0109-3): every pack's materials into one table
    /// under their full labels, then the room from the one pack that gives it.
    ///
    /// # Errors
    /// [`ContentError`], naming the file: one that can't be read, isn't JSON5 of the
    /// expected shape, or holds an invalid value or reference; or the folder, if it holds no
    /// pack, or no pack or two give the room.
    pub fn load(dir: &Path) -> Result<Content, ContentError> {
        let packs = pack::find(dir)?;
        let materials = materials_of(&packs, dir)?;
        let room = room_of(&packs, dir, &materials)?;
        Ok(Content {
            world: World::new(room.terrain, materials),
            spawn_point: room.spawn_point,
            physique: room.physique,
        })
    }

    /// Its parts, moved out.
    pub fn into_parts(self) -> ContentParts {
        ContentParts {
            world: self.world,
            spawn_point: self.spawn_point,
            physique: self.physique,
        }
    }
}

/// Every pack's appearances and materials, in one table under their full labels.
///
/// Cost: each pack's file read once; the table orders every label, O(n log n), once.
fn materials_of(packs: &[Pack], dir: &Path) -> Result<Materials, ContentError> {
    let (mut appearances, mut materials) = (Vec::new(), Vec::new());
    for pack in packs
        .iter()
        .filter(|pack| pack.dir.join(MATERIALS).exists())
    {
        let found = read(&pack.dir, MATERIALS, |text| {
            materials_file::read(text, &pack.name)
        })?;
        appearances.extend(found.appearances);
        materials.extend(found.materials);
    }
    Materials::new(appearances, materials).map_err(|error| in_pack(&error, packs, dir))
}

/// `error`, naming the materials file of the pack whose label it names, or the content
/// folder if it names none.
fn in_pack(error: &MaterialsError, packs: &[Pack], dir: &Path) -> ContentError {
    let label = match error {
        MaterialsError::DuplicateLabel(label) => Some(label),
        MaterialsError::UnknownAppearance { material, .. } => Some(material),
        MaterialsError::TooMany => None,
    };
    let pack = label
        .and_then(|label| pack_of(label))
        .and_then(|name| packs.iter().find(|pack| pack.name == name));
    let file = pack.map_or_else(|| dir.to_path_buf(), |pack| pack.dir.join(MATERIALS));
    ContentError::Invalid {
        file,
        what: error.to_string(),
    }
}

/// The room, from the one pack that gives it.
fn room_of(packs: &[Pack], dir: &Path, materials: &Materials) -> Result<Room, ContentError> {
    let mut giving = packs.iter().filter(|pack| pack.dir.join(ROOM).exists());
    let Some(pack) = giving.next() else {
        let what = "no pack gives the room".to_owned();
        return Err(ContentError::Invalid {
            file: dir.to_path_buf(),
            what,
        });
    };
    if let Some(second) = giving.next() {
        return Err(ContentError::Invalid {
            file: second.dir.join(ROOM),
            what: format!(
                "the room is given by {} too; exactly one pack gives it",
                pack.dir.display()
            ),
        });
    }
    read(&pack.dir, ROOM, |text| {
        room_file::read(text, &pack.name, materials)
    })
}

/// Reads the file `name` in `dir` and makes it into a `T` with `make`, naming the file in
/// any error.
pub(crate) fn read<T>(
    dir: &Path,
    name: &str,
    make: impl FnOnce(&str) -> Result<T, FileError>,
) -> Result<T, ContentError> {
    let file = dir.join(name);
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) => return Err(ContentError::Read { file, error }),
    };
    make(&text).map_err(|error| in_file(file, error))
}

fn in_file(file: PathBuf, error: FileError) -> ContentError {
    match error {
        FileError::Parse(message) => ContentError::Parse { file, message },
        FileError::Invalid(what) => ContentError::Invalid { file, what },
    }
}
