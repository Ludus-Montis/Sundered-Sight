use std::path::Path;

use anatomy::Body;
use body_file::{BodyFileError, BodyPlan};
use form::SenseKind;
use game_sim::{
    materials::{Materials, MaterialsError},
    world::{SenseAbility, World},
};
use host::Development;
use perception::Knowledge;
use quantities::spatial::WorldPosition;
use std::collections::BTreeMap;

use crate::{
    ContentError, character_file,
    content_file::{read, read_if_present},
    file_error::FileError,
    knowing, materials_file,
    naming::pack_of,
    pack::{self, Pack},
    room_file::{self, Room},
};

/// A pack's materials file; any pack may have one.
const MATERIALS: &str = "materials.json5";
/// A pack's room file; exactly one pack has one.
const ROOM: &str = "room.json5";
/// The body plan, beside the room in the pack that gives it (spec 0184, 4.2).
const BODY: &str = "body.json5";

/// The game's content, read and checked (Decision 0109-1): the world it is played in, and
/// where and as what the character starts, knowing what.
pub struct Content {
    world: World,
    spaces: BTreeMap<String, WorldPosition>,
    start: String,
    body: Body,
    senses: BTreeMap<SenseKind, SenseAbility>,
    body_plan: BodyPlan,
    knowledge: Knowledge,
    development: Development,
}

/// [`Content`]'s parts, moved out to build a session from.
pub struct ContentParts {
    /// The room's terrain, made of the content's materials.
    pub world: World,
    /// The dungeon's spaces by name, each with its starting point (spec 0184, 4.1 point 5).
    pub spaces: BTreeMap<String, WorldPosition>,
    /// The space the character starts in, unless the launch names another: one of `spaces`.
    pub start: String,
    /// The character's body, built from the plan (spec 0184, 4.2).
    pub body: Body,
    /// The character's senses, each with its ability.
    pub senses: BTreeMap<SenseKind, SenseAbility>,
    /// The body plan the character's body is built from, with its presets.
    pub body_plan: BodyPlan,
    /// The kinds the character knows, from its background (Decision 0130-5).
    pub knowledge: Knowledge,
    /// What the development commands use (THROWAWAY, spec 0184, 4.1 points 3 and 4).
    pub development: Development,
}

impl Content {
    /// Reads the packs under `dir` (Decision 0109-3): every pack's materials into one table
    /// under their full labels, then the room from the one pack that gives it, then every
    /// pack's kinds and backgrounds, for what the character knows.
    ///
    /// # Errors
    /// [`ContentError`], naming the file: one that can't be read, isn't JSON5 of the
    /// expected shape, or holds an invalid value or reference; or the folder, if it holds no
    /// pack, or no pack or two give the room.
    pub fn load(dir: &Path) -> Result<Content, ContentError> {
        let packs = pack::find(dir)?;
        let materials = materials_of(&packs, dir)?;
        let (room, room_file) = room_of(&packs, dir, &materials)?;
        let knowledge = knowing::knowledge(&packs, dir, &room.background, &room_file)?;
        let pack = room_file.parent().unwrap_or(dir);
        let body_plan = read(pack, BODY, |text| {
            body_file::plan(text).map_err(|error| match error {
                BodyFileError::Format(message) => FileError::Parse(message),
                other => FileError::Invalid(other.to_string()),
            })
        })?;
        let body = read(pack, ROOM, |_| character_file::body(&body_plan, &room.body))?;
        Ok(Content {
            world: World::new(room.terrain, materials),
            spaces: room.spaces,
            start: room.start,
            body,
            senses: room.senses,
            body_plan,
            knowledge,
            development: room.development,
        })
    }

    /// Its parts, moved out.
    pub fn into_parts(self) -> ContentParts {
        ContentParts {
            world: self.world,
            spaces: self.spaces,
            start: self.start,
            body: self.body,
            senses: self.senses,
            body_plan: self.body_plan,
            knowledge: self.knowledge,
            development: self.development,
        }
    }
}

/// Every pack's appearances and materials, in one table under their full labels.
///
/// Cost: each pack's file read once; the table orders every label, O(n log n), once.
fn materials_of(packs: &[Pack], dir: &Path) -> Result<Materials, ContentError> {
    let (mut appearances, mut materials) = (Vec::new(), Vec::new());
    for pack in packs {
        let read_pack = |text: &str| materials_file::read(text, &pack.name);
        let Some(found) = read_if_present(&pack.dir, MATERIALS, read_pack)? else {
            continue;
        };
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

/// The room, from the one pack that gives it, and its file. Each pack's room file is read if
/// it has one, so a second is refused only once it has been read; there is one in practice.
fn room_of(
    packs: &[Pack],
    dir: &Path,
    materials: &Materials,
) -> Result<(Room, std::path::PathBuf), ContentError> {
    let mut rooms = Vec::new();
    for pack in packs {
        let read_pack = |text: &str| room_file::read(text, &pack.name, materials);
        if let Some(room) = read_if_present(&pack.dir, ROOM, read_pack)? {
            rooms.push((pack, room));
        }
    }
    let mut rooms = rooms.into_iter();
    let Some((first, room)) = rooms.next() else {
        let what = "no pack gives the room".to_owned();
        return Err(ContentError::Invalid {
            file: dir.to_path_buf(),
            what,
        });
    };
    if let Some((second, _)) = rooms.next() {
        return Err(ContentError::Invalid {
            file: second.dir.join(ROOM),
            what: format!(
                "the room is given by {} too; exactly one pack gives it",
                first.dir.display()
            ),
        });
    }
    Ok((room, first.dir.join(ROOM)))
}
