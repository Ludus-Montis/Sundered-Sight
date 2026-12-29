use std::{
    fs,
    path::{Path, PathBuf},
};

use game_sim::world::{Physique, World};
use quantities::spatial::WorldPosition;

use crate::{ContentError, file_error::FileError, materials_file, room_file};

/// The materials file, in the content folder.
const MATERIALS: &str = "materials.json5";
/// The room file, in the content folder.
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
    /// Reads `materials.json5`, then `room.json5`, whose fills name its materials, from `dir`.
    ///
    /// # Errors
    /// [`ContentError`], naming the file: one that can't be read, isn't JSON5 of the
    /// expected shape, or holds an invalid value or reference.
    pub fn load(dir: &Path) -> Result<Content, ContentError> {
        let materials = read(dir, MATERIALS, materials_file::read)?;
        let room = read(dir, ROOM, |text| room_file::read(text, &materials))?;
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
