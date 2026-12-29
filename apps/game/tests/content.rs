//! Spec 0130 (3b.1) R3: content loads from JSON5 (`specs/0130-the-stone-thats-soft.md`,
//! Decision 0109-1).
//!
//! Written before the implementation. The repository's `content/` must hold spec 0006's room
//! (spec 0003's fills, the character at (2.5, 2.5) with its 1.8 m body), plus chalk in the
//! north wall from x 2 to 4 m. Broken content is written to folders under Cargo's temporary
//! folder for integration tests, one per test.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use game::{Content, ContentError, ContentParts, content_dir};
use game_sim::{
    materials::{Hardness, MaterialId, Materials},
    terrain::{Terrain, TerrainSample},
    world::Physique,
};
use quantities::{
    motion::Speed,
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};

/// Spec 0003's room as spec 0006 built it, `(min, max, material)`, then the chalk stretch.
const ROOM: [([f64; 3], [f64; 3], &str); 9] = [
    ([0.0, 0.0, -0.5], [10.0, 8.0, 0.0], "soil"),
    ([0.0, 0.0, 0.0], [10.0, 1.0, 2.0], "rock"),
    ([0.0, 7.0, 0.0], [10.0, 8.0, 2.0], "rock"),
    ([0.0, 1.0, 0.0], [1.0, 7.0, 2.0], "rock"),
    ([9.0, 1.0, 0.0], [10.0, 7.0, 2.0], "rock"),
    ([6.0, 1.0, 0.0], [9.0, 4.0, 0.5], "rock"),
    ([7.0, 1.0, 0.0], [9.0, 2.0, 1.0], "rock"),
    ([2.0, 5.0, 0.0], [4.0, 6.0, 0.25], "soil"),
    ([2.0, 7.0, 0.0], [4.0, 8.0, 2.0], "chalk"),
];

/// Valid content, small: one appearance, two materials, one fill.
const MATERIALS: &str = r##"{
  appearances: { "grey-stone": { colour: "#c7c7bd" } },
  materials: {
    rock: { hardness: 6.0, appearance: "grey-stone" },
    chalk: { hardness: 1.0, appearance: "grey-stone" },
  },
}"##;
const ROOM_FILE: &str = r#"{
  spacing: 0.25,
  fills: [{ min: [0.0, 0.0, -1.0], max: [4.0, 4.0, 0.0], material: "rock" }],
  character: { spawn: [1.0, 1.0, 0.0], height: 1.8, step_height: 0.6, walking_speed: 1.5 },
}"#;

fn repository_content() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")
}

fn parts() -> ContentParts {
    Content::load(&repository_content())
        .expect("the repository's content loads")
        .into_parts()
}

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at([x, y, z]: [f64; 3]) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn id(materials: &Materials, label: &str) -> MaterialId {
    materials
        .material_named(label)
        .expect("the content has the material")
}

/// The room spec 0006 built, with `materials`' ids, and the chalk stretch.
fn expected_room(materials: &Materials) -> Terrain {
    let mut terrain = Terrain::new(distance(0.25)).expect("a valid spacing");
    for (min, max, label) in ROOM {
        let bounds = WorldBounds::new(at(min), at(max)).expect("ordered corners");
        terrain
            .fill(bounds, id(materials, label))
            .expect("the room's fills have volume");
    }
    terrain
}

/// Every sample of `terrain` within `bounds`.
fn samples(terrain: &Terrain, bounds: WorldBounds) -> Vec<TerrainSample> {
    let mut read = Vec::new();
    terrain
        .read_block(bounds, &mut read)
        .expect("the bounds lie on sample points");
    read
}

/// A folder of its own for `test`, holding `materials.json5` and `room.json5`.
fn folder(test: &str, materials: &str, room: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("content")
        .join(test);
    fs::create_dir_all(&dir).expect("a temporary folder");
    fs::write(dir.join("materials.json5"), materials).expect("written");
    fs::write(dir.join("room.json5"), room).expect("written");
    dir
}

/// The error loading `dir` gives; the test fails if it loads.
fn refusal(dir: &Path) -> ContentError {
    match Content::load(dir) {
        Ok(_) => panic!("{} should be refused", dir.display()),
        Err(error) => error,
    }
}

/// Checks `error` is `Invalid` in `file`, and that its message names the file and `what`.
fn assert_invalid(error: &ContentError, file: &str, what: &str) {
    let ContentError::Invalid { file: path, .. } = error else {
        panic!("invalid, not {error:?}");
    };
    assert!(path.ends_with(file), "in {file}: {}", path.display());
    let message = error.to_string();
    assert!(message.contains(file), "names {file}: {message}");
    assert!(message.contains(what), "says {what}: {message}");
}

// R3: The repository's content loads, and is spec 0006's room with chalk in it.

#[test]
fn the_content_in_the_repository_loads() {
    assert!(Content::load(&repository_content()).is_ok());
}

#[test]
fn the_content_is_spec_0006s_room() {
    let ContentParts {
        world,
        spawn_point,
        physique,
    } = parts();
    let terrain = world.terrain();
    let expected = expected_room(world.materials());

    assert_eq!(terrain.spacing(), distance(0.25));
    assert_eq!(terrain.extent(), expected.extent(), "the room's extent");
    let extent = expected.extent().expect("the room has an extent");
    assert!(
        samples(terrain, extent) == samples(&expected, extent),
        "every sample is the room's"
    );
    assert_eq!(spawn_point, at([2.5, 2.5, 0.0]));
    assert_eq!(
        physique,
        Physique {
            height: distance(1.8),
            step_height: distance(0.6),
            walking_speed: Speed::from_metres_per_second(1.5).expect("a speed"),
        }
    );
}

#[test]
fn chalk_is_in_the_north_wall() {
    let world = parts().world;
    let (terrain, materials) = (world.terrain(), world.materials());
    let material_at = |x| terrain.sample(at([x, 7.5, 1.0]));

    assert_eq!(
        material_at(3.0),
        Some(id(materials, "chalk")),
        "in the stretch"
    );
    assert_eq!(material_at(1.5), Some(id(materials, "rock")), "west of it");
    assert_eq!(material_at(4.5), Some(id(materials, "rock")), "east of it");
}

#[test]
fn chalk_is_softer_and_looks_like_rock() {
    let world = parts().world;
    let materials = world.materials();
    let material = |label| {
        materials
            .material(id(materials, label))
            .expect("the id names a material")
    };
    let (chalk, rock) = (material("chalk"), material("rock"));

    assert!(chalk.hardness < rock.hardness, "chalk is softer");
    assert!(
        chalk.hardness <= Hardness::from_scale(3.0).expect("on the scale"),
        "soft to any touch (Decision 0094-3)"
    );
    assert_eq!(chalk.appearance, rock.appearance, "one shared appearance");
}

// R3: JSON5's comments, trailing commas and unquoted keys are read.

#[test]
fn json5_is_read() {
    let commented = format!("// What things look like.\n{MATERIALS}\n");
    let dir = folder("json5_is_read", &commented, ROOM_FILE);

    let parts = Content::load(&dir).expect("JSON5 loads").into_parts();
    assert!(parts.world.materials().material_named("chalk").is_some());
    assert_eq!(parts.spawn_point, at([1.0, 1.0, 0.0]));
}

// R3: Broken content is refused, each error naming its file.

#[test]
fn a_missing_file_is_refused() {
    let dir = folder("a_missing_file_is_refused", MATERIALS, ROOM_FILE);
    fs::remove_file(dir.join("room.json5")).expect("removed");

    let error = refusal(&dir);
    let ContentError::Read { file, .. } = &error else {
        panic!("a read error, not {error:?}");
    };
    assert!(file.ends_with("room.json5"), "{file:?}");
    assert!(error.to_string().contains("room.json5"), "{error}");
    assert!(
        error
            .source()
            .is_some_and(<dyn Error>::is::<std::io::Error>),
        "the file system's error is the cause: {error}"
    );
}

#[test]
fn a_file_that_does_not_parse_is_refused() {
    let dir = folder(
        "a_file_that_does_not_parse_is_refused",
        "{ appearances: ",
        ROOM_FILE,
    );

    let error = refusal(&dir);
    let ContentError::Parse { file, .. } = &error else {
        panic!("a parse error, not {error:?}");
    };
    assert!(file.ends_with("materials.json5"), "{file:?}");
    assert!(error.to_string().contains("materials.json5"), "{error}");
}

#[test]
fn each_invalid_value_is_refused_with_its_file() {
    let in_materials = [
        (
            "unknown_appearance",
            MATERIALS.replace(
                "appearance: \"grey-stone\" },\n    chalk",
                "appearance: \"marble\" },\n    chalk",
            ),
            "marble",
        ),
        ("bad_colour", MATERIALS.replace("#c7c7bd", "grey"), "grey"),
        (
            "hardness_off_the_scale",
            MATERIALS.replace("6.0", "11.0"),
            "rock",
        ),
    ];
    for (name, materials, what) in in_materials {
        let dir = folder(&format!("invalid_{name}"), &materials, ROOM_FILE);
        assert_invalid(&refusal(&dir), "materials.json5", what);
    }
    let in_room = [
        (
            "unknown_material",
            ROOM_FILE.replace("\"rock\"", "\"granite\""),
            "granite",
        ),
        (
            "fill_with_no_volume",
            ROOM_FILE.replace("max: [4.0, 4.0, 0.0]", "max: [4.0, 4.0, -1.0]"),
            "fill",
        ),
    ];
    for (name, room, what) in in_room {
        let dir = folder(&format!("invalid_{name}"), MATERIALS, &room);
        assert_invalid(&refusal(&dir), "room.json5", what);
    }
}

#[test]
fn a_label_listed_twice_is_refused() {
    // JSON5 itself allows a key twice, keeping the last; content mustn't drop an entry.
    let twice = MATERIALS.replace(
        "    chalk: { hardness: 1.0",
        "    rock: { hardness: 7.0, appearance: \"grey-stone\" },\n    chalk: { hardness: 1.0",
    );
    let dir = folder("a_label_listed_twice_is_refused", &twice, ROOM_FILE);

    assert_invalid(&refusal(&dir), "materials.json5", "rock");
}

// R3: The content folder is the one given; else beside the executable; else `content/`.

#[test]
fn content_is_found_in_order() {
    let beside = Path::new(env!("CARGO_TARGET_TMPDIR")).join("installed");
    fs::create_dir_all(beside.join("content")).expect("a folder beside the executable");
    let executable = beside.join("sundered-sight");
    let nowhere = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-content-here/sundered-sight");
    let given = PathBuf::from("elsewhere");

    assert_eq!(
        content_dir(Some(given.clone()), Some(executable.clone())),
        given,
        "the folder given wins"
    );
    assert_eq!(
        content_dir(None, Some(executable)),
        beside.join("content"),
        "else the one beside the executable"
    );
    assert_eq!(
        content_dir(None, Some(nowhere)),
        PathBuf::from("content"),
        "else content/ in the working directory"
    );
    assert_eq!(content_dir(None, None), PathBuf::from("content"));
}
