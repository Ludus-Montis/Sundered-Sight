//! Spec 0130 (3b.1) R3: content loads from JSON5 (`specs/0130-the-stone-thats-soft.md`,
//! Decision 0109-1); R3b: in packs, each named by a manifest (Decision 0109-3). 3b.3a R16:
//! materials and appearances give their substance, an appearance's apparent, and the
//! character a sight acuity (Decision 0130-4). 3b.3b R19: kinds, and the background that
//! teaches them (settled points 2 and 3).
//!
//! Written before the implementation. The repository's `content/` must hold one pack,
//! `sundered_sight`, with spec 0006's room (spec 0003's fills, the character at (2.5, 2.5)
//! with its 1.8 m body), plus chalk in the north wall from x 2 to 4 m. Other content is
//! written to a fresh folder per test under Cargo's temporary folder for integration tests;
//! `folder` puts it in one pack, `test_pack`.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use anatomy::{Role, Side, Slider};
use form::SenseKind;
use game::{Content, ContentError, ContentParts, GameError, content_dir, session_starting};
use game_sim::{
    materials::{Hardness, MaterialId, Materials, Substance},
    terrain::{Terrain, TerrainSample},
    world::{Acuity, Physique, SenseAbility, tuning::CLEARANCE_MARGIN},
};
use quantities::{
    motion::Mass,
    spatial::{WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};

/// Spec 0003's room as spec 0006 built it, `(min, max, material)`, then the chalk stretch; since
/// spec 0184 (4.1 point 5) the dungeon's entry, its east wall opened by a 1.75 m door.
const ROOM: [([f64; 3], [f64; 3], &str); 10] = [
    ([0.0, 0.0, -0.5], [10.0, 8.0, 0.0], "soil"),
    ([0.0, 0.0, 0.0], [10.0, 1.0, 2.0], "rock"),
    ([0.0, 7.0, 0.0], [10.0, 8.0, 2.0], "rock"),
    ([0.0, 1.0, 0.0], [1.0, 7.0, 2.0], "rock"),
    ([9.0, 1.0, 0.0], [10.0, 4.0, 2.0], "rock"),
    ([9.0, 5.75, 0.0], [10.0, 7.0, 2.0], "rock"),
    ([6.0, 1.0, 0.0], [9.0, 4.0, 0.5], "rock"),
    ([7.0, 1.0, 0.0], [9.0, 2.0, 1.0], "rock"),
    ([2.0, 5.0, 0.0], [4.0, 6.0, 0.25], "soil"),
    ([2.0, 7.0, 0.0], [4.0, 8.0, 2.0], "chalk"),
];

/// Valid content, small: one appearance, two materials, one fill.
const MATERIALS: &str = r##"{
  appearances: {
    "grey_stone": {
      colour: "#c7c7bd", substance: { hardness: 6.5, roughness: 0.6, coarseness: 0.35, slipperiness: 0.15 },
    },
  },
  materials: {
    rock: {
      substance: { hardness: 6.0, roughness: 0.6, coarseness: 0.35, slipperiness: 0.15 },
      appearance: "grey_stone",
    },
    chalk: {
      substance: { hardness: 1.0, roughness: 0.4, coarseness: 0.1, slipperiness: 0.35 },
      appearance: "grey_stone",
    },
  },
}"##;
const ROOM_FILE: &str = r#"{
  spacing: 0.25,
  fills: [{ min: [0.0, 0.0, -1.0], max: [4.0, 4.0, 0.0], material: "rock" }],
  spaces: { entry: [1.0, 1.0, 0.0], far_side: [3.0, 3.0, 0.0] },
  character: {
    start: "entry", body: { preset: "male", height: 1.8, mass: 80.0, sliders: { leg_muscle: 1.0 } },
    air_steering: 0.3, push: 40.0,
    trial: { jump: "fixed", air_steering: true, weighted: false },
    senses: { touch: { acuity: 4 }, sight: { acuity: 3 } },
  },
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

/// The repository's pack's material `label`, by its full name.
fn id(materials: &Materials, label: &str) -> MaterialId {
    materials
        .material_named(&format!("sundered_sight:{label}"))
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

/// An empty content folder of its own for `test`, emptied of any earlier run's packs.
fn fresh(test: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("content")
        .join(test);
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("an earlier run's folder removed");
    }
    fs::create_dir_all(&dir).expect("a temporary folder");
    dir
}

/// Writes a pack into `content/<folder>`: a manifest naming it `name`, and each file given.
fn pack(content: &Path, folder: &str, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = content.join(folder);
    fs::create_dir_all(&dir).expect("a pack folder");
    fs::write(dir.join("pack.json5"), format!("{{ name: \"{name}\" }}")).expect("written");
    for (file, text) in files {
        fs::write(dir.join(file), text).expect("written");
    }
    // The body plan sits beside the room (spec 0184, 4.2): a pack with a room carries the
    // repository's.
    if files.iter().any(|(file, _)| *file == "room.json5") {
        fs::write(dir.join("body.json5"), body_plan()).expect("written");
    }
    dir
}

/// The repository's body plan (spec 0184, 4.2), which every test pack carries.
fn body_plan() -> String {
    fs::read_to_string(repository_content().join("base/body.json5")).expect("the plan is read")
}

/// A content folder of its own for `test`: one pack, `test_pack`, in `base/`, holding
/// `materials.json5`, `room.json5` and the repository's `body.json5`.
fn folder(test: &str, materials: &str, room: &str) -> PathBuf {
    let content = fresh(test);
    let plan = body_plan();
    let files = [
        ("materials.json5", materials),
        ("room.json5", room),
        ("body.json5", plan.as_str()),
    ];
    pack(&content, "base", "test_pack", &files);
    content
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
fn the_entry_is_spec_0006s_room_with_a_door() {
    let ContentParts {
        world,
        spaces,
        senses,
        ..
    } = parts();
    let terrain = world.terrain();
    let expected = expected_room(world.materials());

    assert_eq!(terrain.spacing(), distance(0.25));
    // Short of x = 10 m by two samples: a sample holds the distance to the nearest surface, so
    // the trench room's walls beyond it change the entry's last samples.
    let entry = WorldBounds::new(at([0.0, 0.0, -0.5]), at([9.5, 8.0, 2.0])).expect("ordered");
    assert!(
        samples(terrain, entry) == samples(&expected, entry),
        "every sample in the entry is the room's"
    );
    assert_eq!(spaces.get("entry"), Some(&at([2.5, 2.5, 0.0])));
    assert_eq!(
        senses,
        [SenseKind::Touch, SenseKind::Sight]
            .into_iter()
            .map(|sense| (sense, of_acuity(4)))
            .collect()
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
fn chalk_is_softer_and_looks_like_paler_stone() {
    let world = parts().world;
    let materials = world.materials();
    let material = |label| {
        materials
            .material(id(materials, label))
            .expect("the id names a material")
    };
    let (chalk, rock) = (material("chalk"), material("rock"));

    assert!(
        chalk.substance.hardness < rock.substance.hardness,
        "chalk is softer"
    );
    assert!(
        chalk.substance.hardness <= Hardness::from_scale(3.0).expect("on the scale"),
        "soft to any touch (Decision 0094-3)"
    );
    // Decision 0130-8: a look of its own, paler, and as hard to the eye as rock.
    assert_ne!(chalk.appearance, rock.appearance, "a look of its own");
    let appearance = |material: game_sim::materials::Material| {
        materials
            .appearance(material.appearance)
            .expect("its appearance")
    };
    let (looks_chalk, looks_rock) = (appearance(chalk), appearance(rock));
    let lightness = |colour: game_sim::materials::SrgbColour| {
        form::PerceivedColour::from_srgb([colour.red, colour.green, colour.blue]).oklab()[0]
    };
    assert!(lightness(looks_chalk.colour) >= 0.9, "white to the eye");
    assert!(lightness(looks_rock.colour) < 0.9, "rock isn't");
    assert_eq!(
        looks_chalk.substance.hardness, looks_rock.substance.hardness,
        "looks as hard"
    );
}

// 3b.3a R16: the repository's content gives texture and apparent values (settled point 1).

/// A substance's roughness, coarseness and slipperiness.
fn values(substance: Substance) -> [f64; 3] {
    [
        substance.roughness.value(),
        substance.coarseness.value(),
        substance.slipperiness.value(),
    ]
}

/// Asserts `texture` holds `expected`, each within rounding.
fn assert_texture(substance: Substance, expected: [f64; 3], what: &str) {
    let found = values(substance);
    let near = found
        .iter()
        .zip(expected)
        .all(|(found, expected)| (found - expected).abs() < 1e-12);
    assert!(near, "{what}: {found:?}, not {expected:?}");
}

#[test]
fn the_content_gives_texture() {
    let world = parts().world;
    let materials = world.materials();
    let material = |label| {
        materials
            .material(id(materials, label))
            .expect("the id names a material")
    };
    let appearance_of = |label| {
        materials
            .appearance(material(label).appearance)
            .expect("its appearance")
    };

    assert_texture(material("chalk").substance, [0.4, 0.1, 0.35], "chalk");
    assert_texture(material("rock").substance, [0.6, 0.35, 0.15], "rock");
    assert_texture(material("soil").substance, [0.6, 0.65, 0.15], "soil");

    let on_the_scale = |scale| Hardness::from_scale(scale).expect("on the scale");
    let grey_stone = appearance_of("rock");
    assert_eq!(grey_stone.substance.hardness, on_the_scale(6.0));
    assert_texture(grey_stone.substance, [0.6, 0.35, 0.15], "grey stone");
    let white_stone = appearance_of("chalk");
    assert_eq!(
        white_stone.substance.hardness,
        on_the_scale(6.0),
        "chalk looks as hard as rock"
    );
    assert_texture(
        white_stone.substance,
        [0.4, 0.1, 0.35],
        "white stone: chalk's texture, as it is (Decision 0130-8)",
    );
    let earth = appearance_of("soil");
    assert_eq!(
        earth.substance.hardness,
        on_the_scale(1.0),
        "soil looks soft"
    );
    assert_texture(earth.substance, [0.6, 0.65, 0.15], "earth");
}

// R3: JSON5's comments, trailing commas and unquoted keys are read.

#[test]
fn json5_is_read() {
    let commented = format!("// What things look like.\n{MATERIALS}\n");
    let dir = folder("json5_is_read", &commented, ROOM_FILE);

    let parts = Content::load(&dir).expect("JSON5 loads").into_parts();
    assert!(
        parts
            .world
            .materials()
            .material_named("test_pack:chalk")
            .is_some()
    );
    assert_eq!(parts.spaces.get("entry"), Some(&at([1.0, 1.0, 0.0])));
    assert_eq!(parts.start, "entry");
}

// R3: Broken content is refused, each error naming its file.

#[test]
fn a_file_that_cannot_be_read_is_refused() {
    let dir = folder(
        "a_file_that_cannot_be_read_is_refused",
        MATERIALS,
        ROOM_FILE,
    );
    // A folder where the file should be: it is there, but can't be read as text.
    let room = dir.join("base/room.json5");
    fs::remove_file(&room).expect("removed");
    fs::create_dir(&room).expect("a folder in its place");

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

/// Room files each with one invalid value: a name, the file, and what its error names.
fn invalid_rooms() -> [(&'static str, String, &'static str); 6] {
    [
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
        (
            "height_below_zero",
            ROOM_FILE.replace("height: 1.8", "height: -1.8"),
            "height",
        ),
        (
            "touch_acuity_of_no_bands",
            ROOM_FILE.replace("acuity: 4", "acuity: 0"),
            "touch acuity",
        ),
        (
            "touch_acuity_not_whole",
            ROOM_FILE.replace("acuity: 4", "acuity: 2.5"),
            "touch acuity",
        ),
        (
            "sight_acuity_of_no_bands",
            ROOM_FILE.replace("acuity: 3", "acuity: 0"),
            "sight acuity",
        ),
    ]
}

/// Spec 0184, 4.1 points 4, 5 and 13: the start and the development settings.
fn invalid_developments() -> [(&'static str, String, &'static str); 4] {
    [
        (
            "unknown_start",
            ROOM_FILE.replace("start: \"entry\"", "start: \"attic\""),
            "attic",
        ),
        // Spec 0184, 4.1 point 13: a jump style the trial doesn't have.
        (
            "unknown_jump_style",
            ROOM_FILE.replace("jump: \"fixed\"", "jump: \"double\""),
            "double",
        ),
        (
            "negative_push",
            ROOM_FILE.replace("push: 40.0", "push: -1.0"),
            "push",
        ),
        (
            "steering_beyond_the_walk",
            ROOM_FILE.replace("air_steering: 0.3", "air_steering: 1.5"),
            "air steering",
        ),
    ]
}

/// Spec 0184, 4.1 points 8 and 10: the body's mass, strength and turn rate.
fn invalid_bodies() -> [(&'static str, String, &'static str); 4] {
    [
        // Spec 0184, 4.2 point 2: a slider outside its range, by name.
        (
            "slider_out_of_range",
            ROOM_FILE.replace("leg_muscle: 1.0", "leg_muscle: 9.0"),
            "leg_muscle",
        ),
        (
            "unknown_slider",
            ROOM_FILE.replace("leg_muscle: 1.0", "tail_length: 1.0"),
            "tail_length",
        ),
        (
            "unknown_preset",
            ROOM_FILE.replace("preset: \"male\"", "preset: \"centaur\""),
            "centaur",
        ),
        (
            "no_mass",
            ROOM_FILE.replace("mass: 80.0", "mass: 0.0"),
            "mass",
        ),
    ]
}

#[test]
fn each_invalid_value_is_refused_with_its_file() {
    let in_materials = [
        (
            "unknown_appearance",
            MATERIALS.replace(
                "appearance: \"grey_stone\",\n    },\n    chalk",
                "appearance: \"marble\",\n    },\n    chalk",
            ),
            "marble",
        ),
        ("bad_colour", MATERIALS.replace("#c7c7bd", "grey"), "grey"),
        (
            "hardness_off_the_scale",
            MATERIALS.replace("6.0", "11.0"),
            "rock",
        ),
        (
            "apparent_hardness_off_the_scale",
            MATERIALS.replace("6.5", "11.0"),
            "grey_stone",
        ),
        (
            "texture_above_one",
            MATERIALS.replace("roughness: 0.4", "roughness: 1.5"),
            "chalk",
        ),
        (
            "texture_below_nought",
            MATERIALS.replace("slipperiness: 0.35", "slipperiness: -0.1"),
            "chalk",
        ),
    ];
    for (name, materials, what) in in_materials {
        let dir = folder(&format!("invalid_{name}"), &materials, ROOM_FILE);
        assert_invalid(&refusal(&dir), "materials.json5", what);
    }
    let rooms = invalid_rooms().into_iter().chain(invalid_developments());
    for (name, room, what) in rooms.chain(invalid_bodies()) {
        let dir = folder(&format!("invalid_{name}"), MATERIALS, &room);
        assert_invalid(&refusal(&dir), "room.json5", what);
    }
}

// 3b.3a R16: a value left out is refused as any missing field is, naming it.

#[test]
fn each_missing_value_is_refused_by_name() {
    let cases = [
        (
            "missing_texture",
            MATERIALS.replace("roughness: 0.4, ", ""),
            ROOM_FILE.to_owned(),
            ("materials.json5", "roughness"),
        ),
        (
            "missing_apparent_hardness",
            MATERIALS.replace("hardness: 6.5, ", ""),
            ROOM_FILE.to_owned(),
            ("materials.json5", "hardness"),
        ),
        (
            "unknown_sense",
            MATERIALS.to_owned(),
            ROOM_FILE.replace("sight: { acuity: 3 }", "smell: { acuity: 3 }"),
            ("room.json5", "smell"),
        ),
    ];
    for (name, materials, room, (file, field)) in cases {
        let error = refusal(&folder(name, &materials, &room));
        let ContentError::Parse { file: path, .. } = &error else {
            panic!("{name}: a parse error, not {error:?}");
        };
        assert!(
            path.ends_with(file),
            "{name}: in {file}: {}",
            path.display()
        );
        let message = error.to_string();
        assert!(message.contains(field), "{name}: names {field}: {message}");
    }
}

/// A sense ability of `bands` acuity.
fn of_acuity(bands: u16) -> SenseAbility {
    SenseAbility {
        acuity: Acuity::new(NonZeroU16::new(bands).expect("test count is not zero")),
    }
}

// #169 fix 7 (Decision 0169-6): a character's senses are keyed by name, any sense there is;
// a sense left out is one it lacks.

#[test]
fn a_character_may_lack_a_sense() {
    let room = ROOM_FILE.replace(", sight: { acuity: 3 }", "");
    let dir = folder("a_character_may_lack_a_sense", MATERIALS, &room);

    let senses = Content::load(&dir).expect("loads").into_parts().senses;
    assert_eq!(
        senses,
        [(SenseKind::Touch, of_acuity(4))].into_iter().collect(),
        "touch, and no sight"
    );
}

#[test]
fn a_character_may_have_any_sense_there_is() {
    let room = ROOM_FILE.replace(
        "sight: { acuity: 3 }",
        "sight: { acuity: 3 }, echolocation: { acuity: 2 }",
    );
    let dir = folder("a_character_may_have_any_sense", MATERIALS, &room);

    let senses = Content::load(&dir).expect("loads").into_parts().senses;
    assert_eq!(senses.get(&SenseKind::Echolocation), Some(&of_acuity(2)));
}

#[test]
fn a_label_listed_twice_is_refused() {
    // JSON5 itself allows a key twice, keeping the last; content mustn't drop an entry.
    let twice = MATERIALS.replace(
        "    chalk: {",
        "    rock: {\n      substance: { hardness: 7.0, roughness: 0.6, coarseness: 0.35, slipperiness: 0.15 },\n      appearance: \"grey_stone\",\n    },\n    chalk: {",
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

// R3b: Content comes in packs, each named by its manifest; labels are namespaced by pack.

/// A pack's materials: `marble`, looking like white stone, and nothing else.
const MARBLE: &str = r##"{
  appearances: {
    "white_stone": {
      colour: "#f0f0ec", substance: { hardness: 3.0, roughness: 0.2, coarseness: 0.2, slipperiness: 0.4 },
    },
  },
  materials: {
    marble: {
      substance: { hardness: 3.0, roughness: 0.2, coarseness: 0.2, slipperiness: 0.4 },
      appearance: "white_stone",
    },
  },
}"##;

#[test]
fn materials_are_known_by_their_packs_name() {
    let world = parts().world;
    let materials = world.materials();

    for label in ["soil", "rock", "chalk"] {
        let full = format!("sundered_sight:{label}");
        assert!(materials.material_named(&full).is_some(), "{full}");
        assert_eq!(
            materials.material_named(label),
            None,
            "not by {label} alone"
        );
    }
}

#[test]
fn a_pack_refers_to_another_by_full_name() {
    let content = fresh("a_pack_refers_to_another_by_full_name");
    // The room's pack names its own rock bare, and marble by the other pack's name.
    let room = ROOM_FILE.replace(
        r#"material: "rock" }]"#,
        r#"material: "rock" }, { min: [0.0, 0.0, -2.0], max: [4.0, 4.0, -1.0], material: "marble_pack:marble" }]"#,
    );
    pack(
        &content,
        "a_stone",
        "stone",
        &[("materials.json5", MATERIALS), ("room.json5", &room)],
    );
    pack(
        &content,
        "b_marble",
        "marble_pack",
        &[("materials.json5", MARBLE)],
    );

    let world = Content::load(&content)
        .expect("both packs load")
        .into_parts()
        .world;
    let (terrain, materials) = (world.terrain(), world.materials());
    let named = |full: &str| materials.material_named(full);
    assert!(
        named("stone:chalk").is_some(),
        "the room's pack's materials"
    );
    assert!(
        named("marble_pack:marble").is_some(),
        "the other pack's, in one table"
    );
    assert_eq!(terrain.sample(at([1.0, 1.0, -0.5])), named("stone:rock"));
    assert_eq!(
        terrain.sample(at([1.0, 1.0, -1.5])),
        named("marble_pack:marble")
    );
}

#[test]
fn two_packs_with_one_name_are_refused() {
    let content = fresh("two_packs_with_one_name_are_refused");
    let files = [("materials.json5", MATERIALS), ("room.json5", ROOM_FILE)];
    pack(&content, "first_folder", "stone", &files);
    pack(
        &content,
        "second_folder",
        "stone",
        &[("materials.json5", MARBLE)],
    );

    let error = refusal(&content);
    assert_invalid(&error, "pack.json5", "stone");
    let message = error.to_string();
    assert!(
        message.contains("first_folder") && message.contains("second_folder"),
        "names both folders: {message}"
    );
}

#[test]
fn an_invalid_pack_name_is_refused() {
    for name in [
        "Stone",
        "stone pack",
        "stone:pack",
        "",
        "_",
        "_stone",
        "stone_",
        "light-stone",
    ] {
        let content = fresh("an_invalid_pack_name_is_refused");
        let files = [("materials.json5", MATERIALS), ("room.json5", ROOM_FILE)];
        pack(&content, "base", name, &files);

        assert_invalid(&refusal(&content), "pack.json5", &format!("{name:?}"));
    }
}

#[test]
fn a_label_with_a_namespace_is_refused() {
    let materials = MATERIALS.replace("    chalk:", "    \"other:chalk\":");
    let dir = folder("a_label_with_a_namespace_is_refused", &materials, ROOM_FILE);

    assert_invalid(&refusal(&dir), "materials.json5", "other:chalk");
}

#[test]
fn an_invalid_label_is_refused() {
    for label in ["grey-stone", "_chalk", "chalk_", "Chalk", "soft__chalk"] {
        let materials = MATERIALS.replace("    chalk:", &format!("    \"{label}\":"));
        let dir = folder("an_invalid_label_is_refused", &materials, ROOM_FILE);

        assert_invalid(&refusal(&dir), "materials.json5", label);
    }
}

#[test]
fn a_folder_without_a_manifest_is_passed_over() {
    let dir = folder(
        "a_folder_without_a_manifest_is_passed_over",
        MATERIALS,
        ROOM_FILE,
    );
    let notes = dir.join("notes");
    fs::create_dir_all(&notes).expect("a folder");
    fs::write(notes.join("materials.json5"), "not JSON5 at all").expect("written");

    assert!(
        Content::load(&dir).is_ok(),
        "only folders with a pack.json5 are packs"
    );
}

#[test]
fn no_pack_is_refused() {
    let content = fresh("no_pack_is_refused");

    let error = refusal(&content);
    assert!(matches!(error, ContentError::Invalid { .. }), "{error:?}");
    assert!(error.to_string().contains("no pack"), "{error}");
}

#[test]
fn no_room_is_refused() {
    let content = fresh("no_room_is_refused");
    pack(&content, "base", "stone", &[("materials.json5", MATERIALS)]);

    let error = refusal(&content);
    assert!(matches!(error, ContentError::Invalid { .. }), "{error:?}");
    assert!(
        error.to_string().contains("no pack gives the room"),
        "{error}"
    );
}

#[test]
fn two_rooms_are_refused() {
    let content = fresh("two_rooms_are_refused");
    let files = [("materials.json5", MATERIALS), ("room.json5", ROOM_FILE)];
    pack(&content, "first_folder", "stone", &files);
    pack(&content, "second_folder", "more_stone", &files);

    let error = refusal(&content);
    assert_invalid(&error, "room.json5", "room");
    let message = error.to_string();
    assert!(
        message.contains("first_folder") && message.contains("second_folder"),
        "names both packs' folders: {message}"
    );
}

// 3b.3b R19: content teaches kinds, through the character's background.

/// Sight's report at acuity 4 of a region solid throughout, looking as an appearance with
/// apparent hardness `hardness` (0 to 10) and texture `texture`.
fn seen_solid(hardness: f64, texture: [f64; 3]) -> observation::Observation {
    use std::sync::Arc;

    use form::{
        Bands, Feature, Palette, PlaceForm, Property, RegionIndex, SampledVolume, VolumeSample,
    };
    use observation::{Noticed, Observation, ObserverId, SenseKind};
    use quantities::{spatial::SurfaceDistance, time::SimTime};

    let four = NonZeroU16::new(4).expect("4 is not zero");
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "0 to 3"
    )]
    let band = |fraction: f64| {
        let index = (fraction * 4.0).floor().min(3.0) as u16;
        Bands::new(index, index + 1, four).expect("within 4")
    };
    let [roughness, coarseness, slipperiness] = texture;
    let look = [
        Feature::Banded(Property::Hardness, band(hardness / 10.0)),
        Feature::Banded(Property::Roughness, band(roughness)),
        Feature::Banded(Property::Coarseness, band(coarseness)),
        Feature::Banded(Property::Slipperiness, band(slipperiness)),
    ];
    let mut palette = Palette::new();
    let entry = palette.entry_for(&look).expect("room in the palette");
    let distance = SurfaceDistance::from_metres(-1.0).expect("finite");
    let samples = vec![VolumeSample { distance, entry }; 20 * 20 * 20];
    let region = RegionIndex { x: 0, y: 0, z: 0 };
    let volume = SampledVolume::new(region, samples, palette).expect("whole");
    Observation {
        observer: ObserverId::new(0),
        sense: SenseKind::Sight,
        when: SimTime::START,
        noticed: Noticed::Place(PlaceForm::Region(Arc::new(volume))),
    }
}

/// What a character knowing `knowledge` takes a look to be on first sight, as
/// [`seen_solid`] gives it: the name of its guess and of its broader kind.
fn taken_for(
    knowledge: perception::Knowledge,
    hardness: f64,
    texture: [f64; 3],
) -> (Option<String>, Option<String>) {
    let mut perception = perception::Perception::knowing(knowledge);
    perception.believe(&seen_solid(hardness, texture));
    perception
        .beliefs()
        .find_map(|belief| match belief.content {
            view::BeliefContent::Look { reading, .. } => Some((
                reading.guess.and_then(|guess| guess.kind.name),
                reading.broader.and_then(|kind| kind.name),
            )),
            _ => None,
        })
        .expect("the look is matched")
}

#[test]
fn the_background_teaches_kinds() {
    let knowledge = || parts().knowledge;
    assert_eq!(
        taken_for(knowledge(), 6.0, [0.6, 0.35, 0.15]),
        (Some("stone".to_owned()), Some("rock".to_owned())),
        "grey stone looks like stone, a kind of rock"
    );
    assert_eq!(
        taken_for(knowledge(), 1.0, [0.6, 0.65, 0.15]),
        (Some("earth".to_owned()), None),
        "earth looks like earth"
    );
}

/// Kinds as the repository gives them, in a pack of their own.
const KINDS: &str = r#"{
  kinds: {
    rock: { name: "rock" },
    stone: { name: "stone", kind_of: "rock", hardness: [5, 10], roughness: [0.5, 1] },
    earth: { name: "earth", hardness: [0, 2.5], coarseness: [0.5, 1] },
  },
}"#;
const BACKGROUNDS: &str = r#"{
  upbringing: { debug: { teaches: ["rock", "stone", "earth"] } },
  profession: { mason: { teaches: ["stone", "rock"] } },
}"#;

/// A content folder for `test` whose one pack gives `kinds`, `backgrounds` and a room whose
/// character has `background`.
fn knowing(test: &str, kinds: &str, backgrounds: &str, background: &str) -> PathBuf {
    let room = ROOM_FILE.replace(
        "sight: { acuity: 3 } },",
        &format!("sight: {{ acuity: 3 }} }}, background: {background},"),
    );
    let content = fresh(test);
    let files = [
        ("materials.json5", MATERIALS),
        ("room.json5", room.as_str()),
        ("kinds.json5", kinds),
        ("backgrounds.json5", backgrounds),
    ];
    pack(&content, "base", "test_pack", &files);
    content
}

const DEBUG_AND_MASON: &str = r#"{ upbringing: "debug", profession: ["mason"] }"#;

#[test]
fn a_kind_taught_twice_is_known_once() {
    let dir = knowing("a_kind_taught_twice", KINDS, BACKGROUNDS, DEBUG_AND_MASON);
    let knowledge = Content::load(&dir).expect("loads").into_parts().knowledge;

    assert_eq!(
        taken_for(knowledge, 6.0, [0.6, 0.35, 0.15]),
        (Some("stone".to_owned()), Some("rock".to_owned())),
        "one stone, not two candidates"
    );
}

#[test]
fn a_room_without_a_background_knows_nothing() {
    let dir = folder("a_room_without_a_background", MATERIALS, ROOM_FILE);
    let knowledge = Content::load(&dir).expect("loads").into_parts().knowledge;

    assert_eq!(taken_for(knowledge, 6.0, [0.6, 0.35, 0.15]), (None, None));
}

/// One change to the kinds, backgrounds or room of a pack that loads, and the file and word
/// its refusal names: `(name, file changed, text replaced, replacement, word named)`.
type Case = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

/// The content `case` changes, refused as its `ContentError`.
fn refused(prefix: &str, (name, file, from, to, _): Case) -> ContentError {
    let change = |text: &str, which| {
        if file == which {
            text.replace(from, to)
        } else {
            text.to_owned()
        }
    };
    let background = if file == "room.json5" {
        to
    } else {
        DEBUG_AND_MASON
    };
    let dir = knowing(
        &format!("{prefix}_{name}"),
        &change(KINDS, "kinds.json5"),
        &change(BACKGROUNDS, "backgrounds.json5"),
        background,
    );
    refusal(&dir)
}

const INVALID: [Case; 11] = [
    ("hardness_off", "kinds.json5", "[5, 10]", "[5, 11]", "stone"),
    (
        "falling",
        "kinds.json5",
        "coarseness: [0.5, 1]",
        "coarseness: [1, 0.5]",
        "earth",
    ),
    (
        "unknown_broader",
        "kinds.json5",
        "kind_of: \"rock\"",
        "kind_of: \"granite\"",
        "granite",
    ),
    (
        "unknown_kind",
        "backgrounds.json5",
        "\"stone\", \"rock\"",
        "\"stone\", \"slate\"",
        "slate",
    ),
    (
        "unknown_element",
        "room.json5",
        "",
        r#"{ upbringing: "palace" }"#,
        "palace",
    ),
    (
        "unknown_category",
        "backgrounds.json5",
        "profession",
        "guild",
        "guild",
    ),
    (
        "unknown_category_in_room",
        "room.json5",
        "",
        r#"{ guild: ["mason"] }"#,
        "guild",
    ),
    (
        "core_as_a_list",
        "room.json5",
        "",
        r#"{ upbringing: ["debug"] }"#,
        "one element",
    ),
    (
        "optional_as_one",
        "room.json5",
        "",
        r#"{ upbringing: "debug", profession: "mason" }"#,
        "list",
    ),
    (
        "category_twice",
        "room.json5",
        "",
        r#"{ upbringing: "debug", upbringing: "debug" }"#,
        "twice",
    ),
    (
        "label_twice",
        "kinds.json5",
        "    earth: {",
        "    stone: { name: \"stone\" },\n    earth: {",
        "stone",
    ),
];

#[test]
fn each_invalid_kind_or_background_is_refused() {
    for case in INVALID {
        let (_, file, _, _, what) = case;
        assert_invalid(&refused("kinds_invalid", case), file, what);
    }
}

const UNREADABLE: [Case; 3] = [
    (
        "unknown_property",
        "kinds.json5",
        "coarseness",
        "wetness",
        "wetness",
    ),
    (
        "missing_name",
        "kinds.json5",
        "name: \"earth\", ",
        "",
        "name",
    ),
    (
        "missing_teaches",
        "backgrounds.json5",
        "{ teaches: [\"stone\", \"rock\"] }",
        "{}",
        "teaches",
    ),
];

#[test]
fn each_unreadable_kind_or_background_is_refused_by_name() {
    for case in UNREADABLE {
        let (name, file, _, _, what) = case;
        let error = refused("kinds_unparsed", case);
        let ContentError::Parse { file: path, .. } = &error else {
            panic!("{name}: a parse error, not {error:?}");
        };
        assert!(
            path.ends_with(file),
            "{name}: in {file}: {}",
            path.display()
        );
        assert!(
            error.to_string().contains(what),
            "{name}: names {what}: {error}"
        );
    }
}

#[test]
fn an_unknown_category_lists_the_categories() {
    let backgrounds = BACKGROUNDS.replace("profession", "guild");
    let dir = knowing(
        "unknown_category_listed",
        KINDS,
        &backgrounds,
        DEBUG_AND_MASON,
    );

    let message = refusal(&dir).to_string();
    for category in ["heritage", "upbringing", "age", "profession", "faith"] {
        assert!(message.contains(category), "lists {category}: {message}");
    }
}

#[test]
fn teaching_a_kind_teaches_what_it_is_a_kind_of() {
    let only_stone = r#"{ upbringing: { debug: { teaches: ["stone"] } } }"#;
    let dir = knowing(
        "teaches_broader",
        KINDS,
        only_stone,
        r#"{ upbringing: "debug" }"#,
    );
    let knowledge = Content::load(&dir).expect("loads").into_parts().knowledge;

    assert_eq!(
        taken_for(knowledge, 6.0, [0.6, 0.35, 0.15]),
        (Some("stone".to_owned()), Some("rock".to_owned())),
        "stone, a kind of rock, though only stone was taught"
    );
}

#[test]
fn a_kind_may_give_any_sense_its_own_range_and_no_other() {
    let kinds = |sense: &str| {
        format!(
            r#"{{ kinds: {{ slate: {{ name: "slate", by_sense: {{ {sense}: {{ hardness: [0, 2.5] }} }} }} }} }}"#
        )
    };
    let backgrounds = r#"{ upbringing: { debug: { teaches: ["slate"] } } }"#;
    let echoed = knowing(
        "by_any_sense",
        &kinds("echolocation"),
        backgrounds,
        r#"{ upbringing: "debug" }"#,
    );
    assert!(Content::load(&echoed).is_ok(), "echolocation is a sense");

    let smelt = knowing(
        "by_no_sense",
        &kinds("smell"),
        backgrounds,
        r#"{ upbringing: "debug" }"#,
    );
    let error = refusal(&smelt);
    assert!(
        matches!(error, ContentError::Parse { .. }),
        "a parse error, as an unknown property is: {error:?}"
    );
    assert!(error.to_string().contains("smell"), "names it: {error}");
}

#[test]
fn a_kind_may_give_one_sense_its_own_range() {
    // Slate looks soft to sight, whatever its hardness to touch: grey stone, which looks hard,
    // isn't slate; without the range for sight, it would be.
    let kinds = r#"{
      kinds: {
        slate: { name: "slate", hardness: [5, 10], by_sense: { sight: { hardness: [0, 2.5] } } },
      },
    }"#;
    let backgrounds = r#"{ upbringing: { debug: { teaches: ["slate"] } } }"#;
    let dir = knowing("by_sense", kinds, backgrounds, r#"{ upbringing: "debug" }"#);
    let knowledge = || Content::load(&dir).expect("loads").into_parts().knowledge;

    assert_eq!(taken_for(knowledge(), 6.0, [0.6, 0.35, 0.15]), (None, None));
    assert_eq!(
        taken_for(knowledge(), 1.0, [0.6, 0.35, 0.15]),
        (Some("slate".to_owned()), None),
        "what looks soft is slate"
    );
}

// --- Spec 0184, 4.1 R11: the dungeon ---

#[test]
fn the_dungeon_loads_with_its_spaces() {
    let parts = parts();

    let names: Vec<&str> = parts.spaces.keys().map(String::as_str).collect();
    assert_eq!(names, ["entry", "exit", "guard_room", "store", "trench"]);
    assert_eq!(parts.start, "entry");
}

/// Where the session first shows the character: its own presence in the first updates.
fn first_shown(session: &mut Box<dyn api::Session>) -> WorldPosition {
    session
        .updates()
        .into_iter()
        .find_map(|update| match update {
            api::Update::Add(view::Belief {
                content:
                    view::BeliefContent::Presence {
                        location: view::BeliefLocation::At { at, .. },
                        ..
                    },
                ..
            }) => Some(at),
            _ => None,
        })
        .expect("the character is shown")
}

#[test]
fn the_character_starts_in_its_space() {
    let content = repository_content();
    let spaces = parts().spaces;

    let mut by_default = session_starting(&content, None).expect("the session starts");
    let mut in_the_store = session_starting(&content, Some("store")).expect("the session starts");

    assert_eq!(Some(&first_shown(&mut by_default)), spaces.get("entry"));
    assert_eq!(Some(&first_shown(&mut in_the_store)), spaces.get("store"));
}

/// The first development line `session` shows.
fn first_development_line(session: &mut Box<dyn api::Session>) -> String {
    session
        .updates()
        .into_iter()
        .find_map(|update| match update {
            api::Update::Development(line) => Some(line),
            _ => None,
        })
        .expect("the session shows a development line")
}

/// Spec 0184, 4.1 point 13: the owner's choice while playing, as the dungeon's content gives it.
#[test]
fn the_character_starts_with_its_trial() {
    let mut session = session_starting(&repository_content(), None).expect("the session starts");

    let line = first_development_line(&mut session);

    for shown in ["release cuts the rise", "air steering on", "weighted on"] {
        assert!(line.contains(shown), "{line:?} shows {shown:?}");
    }
}

#[test]
fn an_unknown_start_is_refused() {
    let refused = session_starting(&repository_content(), Some("attic"));

    assert!(
        matches!(refused, Err(GameError::UnknownStart(ref name)) if name == "attic"),
        "refused, naming it"
    );
}

/// The trench's near and far edges along x, at the trench space's y: where the floor's top
/// first drops below it, and where it comes back.
fn trench_edges(terrain: &Terrain, from: WorldPosition) -> (f64, f64) {
    let top = |x: f64| {
        terrain
            .surfaces_at(coordinate(x), from.y)
            .first()
            .map_or(f64::NEG_INFINITY, |s| s.elevation.metres())
    };
    let steps = (0..400).map(|i| from.x.metres() + f64::from(i) * 0.05);
    let near = steps
        .clone()
        .find(|&x| top(x) < -0.1)
        .expect("a trench ahead");
    let far = steps
        .filter(|&x| x > near)
        .find(|&x| top(x) > -0.1)
        .expect("the trench ends");
    (near, far)
}

/// The character run up east from the trench space, holding a jump for `hold` ticks so that
/// it is released at the near edge; where it is two seconds later.
fn jump_the_trench(hold: u32) -> (WorldPosition, (f64, f64)) {
    let ContentParts {
        mut world,
        spaces,
        body,
        senses,
        ..
    } = parts();
    let start = *spaces.get("trench").expect("the dungeon has a trench");
    let edges = trench_edges(world.terrain(), start);
    let id = world
        .spawn_creature(start, body, senses)
        .expect("the space is free");
    let east = quantities::spatial::Direction::from_components(1.0, 0.0, 0.0).expect("a way");
    world
        .set_intent(id, game_sim::intent::Intent::Move(east))
        .expect("the creature exists");
    let begin_at = edges.0 - 0.05 * f64::from(hold) - 0.02;
    let mut begun = false;
    for _ in 0..400 {
        let x = world.position_of(id).expect("it exists").x.metres();
        if !begun && x >= begin_at {
            world.begin_jump(id).expect("it exists");
            begun = true;
        }
        if begun && x >= edges.0 - 0.02 {
            world.jump(id).expect("it exists");
            break;
        }
        world.step();
    }
    world
        .set_intent(id, game_sim::intent::Intent::Stop)
        .expect("the creature exists");
    for _ in 0..60 {
        world.step();
    }
    (world.position_of(id).expect("it exists"), edges)
}

#[test]
fn the_trench_is_cleared_by_a_full_jump() {
    let (jumped, (_, far)) = jump_the_trench(8);
    let (hopped, _) = jump_the_trench(0);

    assert!(
        jumped.x.metres() > far,
        "cleared it: {jumped:?}, the far edge at {far}"
    );
    assert!(jumped.z.metres().abs() <= 1e-9, "on the floor beyond");
    assert!(hopped.z.metres() < -0.5, "a hop falls in: {hopped:?}");
}

/// Spec 0184, 4.1 R11: a body that falls into the trench climbs out by its steps, north along
/// it and then west onto the floor (found missing in play, 2027-01-01).
#[test]
fn the_trench_steps_lead_out() {
    let ContentParts {
        mut world,
        spaces,
        body,
        senses,
        ..
    } = parts();
    let start = *spaces.get("trench").expect("the dungeon has a trench");
    let (near, _) = trench_edges(world.terrain(), start);
    let id = world
        .spawn_creature(start, body, senses)
        .expect("the space is free");
    let way = |x, y| {
        game_sim::intent::Intent::Move(
            quantities::spatial::Direction::from_components(x, y, 0.0).expect("a way"),
        )
    };
    // East until it walks off into the trench, then no move, so it doesn't mantle out of the
    // far side (point 11); then north up the steps, and west out.
    world
        .set_intent(id, way(1.0, 0.0))
        .expect("the creature exists");
    while world.motion_of(id).expect("it exists").on_ground {
        world.step();
    }
    let stop = game_sim::intent::Intent::Stop;
    for (intent, ticks) in [(stop, 60), (way(0.0, 1.0), 120), (way(-1.0, 0.0), 60)] {
        world.set_intent(id, intent).expect("the creature exists");
        for _ in 0..ticks {
            world.step();
        }
    }
    let out = world.position_of(id).expect("it exists");

    assert!(out.z.metres().abs() <= 1e-9, "on the floor: {out:?}");
    assert!(out.x.metres() < near, "back west of the trench: {out:?}");
}

/// Spec 0184, 4.1 R4a: a full jump north-east towards the top of the trench's stairs, in the
/// owner's trial, drops past the floor's lip beside the north wall and stays out of the wall
/// (found in play, 2027-01-01: it sank in and stuck).
#[test]
fn a_jump_at_the_top_of_the_trench_stairs_stays_out_of_the_north_wall() {
    let ContentParts {
        mut world,
        body,
        senses,
        development,
        ..
    } = parts();
    let at = WorldPosition::new(coordinate(12.8), coordinate(5.96), coordinate(0.0));
    let id = world
        .spawn_creature(at, body, senses)
        .expect("the floor is free");
    world.set_trial(id, development.trial).expect("it exists");
    let north_east = quantities::spatial::Direction::from_components(1.0, 1.0, 0.0).expect("a way");
    world.look(id, north_east).expect("it exists");
    world
        .set_intent(id, game_sim::intent::Intent::Move(north_east))
        .expect("it exists");

    for tick in 0..60 {
        if tick == 5 {
            world.begin_jump(id).expect("it exists");
        }
        if tick == 13 {
            world.jump(id).expect("it exists");
        }
        world.step();
        let y = world.position_of(id).expect("it exists").y.metres();
        assert!(
            y <= 7.0 - 0.25 + 1e-9,
            "tick {tick}: into the north wall at y {y}"
        );
    }
}

/// Spec 0184, 4.1 R13: a release's zip holds `BUILD.txt` beside `content/`, naming the build;
/// the game reads it to show. Run from the repository, there is none.
#[test]
fn the_build_is_read_from_beside_the_content() {
    let folder = std::env::temp_dir().join(format!("sundered-build-{}", std::process::id()));
    let content = folder.join("content");
    std::fs::create_dir_all(&content).expect("a temporary folder");
    std::fs::write(folder.join("BUILD.txt"), "pr9-abc1234 fix/air-corners\n").expect("written");

    let read = game::build_beside(&content);
    std::fs::remove_dir_all(&folder).expect("tidied");

    assert_eq!(read.as_deref(), Some("pr9-abc1234 fix/air-corners"));
    assert_eq!(
        game::build_beside(&repository_content()),
        None,
        "none in the repository"
    );
}

/// Spec 0184, 4.1 R4: walking south-west (226°) down the trench's stairs beside its west side,
/// from where the owner walked it, goes on down (found in play, 2027-01-01: it stopped at
/// (13.65, 6.00, -0.25)).
#[test]
fn walking_down_the_trench_stairs_beside_its_side_goes_on_down() {
    let ContentParts {
        mut world,
        body,
        senses,
        development,
        ..
    } = parts();
    let at = WorldPosition::new(coordinate(14.29), coordinate(6.59), coordinate(-0.25));
    let id = world
        .spawn_creature(at, body, senses)
        .expect("the step is free");
    world.set_trial(id, development.trial).expect("it exists");
    let (x, y) = (226.0_f64.to_radians().sin(), 226.0_f64.to_radians().cos());
    let way = quantities::spatial::Direction::from_components(x, y, 0.0).expect("a way");
    world.look(id, way).expect("it exists");
    world
        .set_intent(id, game_sim::intent::Intent::Move(way))
        .expect("it exists");

    for _ in 0..60 {
        world.step();
    }
    let walked = world.position_of(id).expect("it exists");

    assert!(walked.y.metres() < 5.5, "on down the stairs: {walked:?}");
}

/// Spec 0184, 4.1 point 10 (owner, 2027-01-01): the margin is the baseline character's, not
/// every body's. The repository's character clears its step height with it...
#[test]
fn the_character_clears_its_step_with_the_margin() {
    let ContentParts { body, senses, .. } = parts();
    let physique = Physique::of(&body, senses);

    let clears = physique.jump_clearance().metres();
    let needs = CLEARANCE_MARGIN * physique.capsule.step_height.metres();

    assert!(
        clears >= needs,
        "its full jump lifts its feet {clears} m, short of {needs} m"
    );
}

/// ...and a body too weak to jump its own step still loads: a weak or hurt creature moves less
/// freely, rather than not existing.
#[test]
fn a_body_too_weak_to_jump_its_step_loads() {
    let folder = std::env::temp_dir().join(format!("sundered-weak-{}", std::process::id()));
    let pack = folder.join("base");
    std::fs::create_dir_all(&pack).expect("a temporary folder");
    for entry in std::fs::read_dir(repository_content().join("base")).expect("the base pack") {
        let entry = entry.expect("an entry");
        std::fs::copy(entry.path(), pack.join(entry.file_name())).expect("copied");
    }
    for file in std::fs::read_dir(repository_content()).expect("the content") {
        let file = file.expect("an entry");
        if file.path().is_file() {
            std::fs::copy(file.path(), folder.join(file.file_name())).expect("copied");
        }
    }
    let room = std::fs::read_to_string(pack.join("room.json5")).expect("the room");
    std::fs::write(
        pack.join("room.json5"),
        room.replace("sliders: {", "sliders: { muscle_quality: 0.3, "),
    )
    .expect("written");

    let loaded = Content::load(&folder);
    std::fs::remove_dir_all(&folder).expect("tidied");

    let ContentParts { body, senses, .. } = loaded.expect("a weak body loads").into_parts();
    let physique = Physique::of(&body, senses);
    assert!(physique.jump_clearance().metres() < physique.capsule.step_height.metres() * 1.25);
}

// Spec 0184 R23: the character's body from content (4.2 points 2, 6 and 12; Decisions 0184-10,
// 0184-13): de Leva's plan, its presets, and the character's sliders in place of its values.

fn within(actual: f64, expected: f64, share: f64) -> bool {
    (actual - expected).abs() <= share * expected
}

#[test]
fn the_character_moves_as_it_did() {
    let body = parts().body;
    assert!((body.height().metres() - 1.8).abs() <= 1e-9, "stands 1.8 m");
    assert!(
        within(body.leg_length().metres(), 0.93, 0.05),
        "hips near 0.93 m"
    );
    assert!(
        within(body.capsule_radius().metres(), 0.28, 0.1),
        "about 0.28 m round: the trunk, leaned (point 5)"
    );
    let walking = body.walking_speed().metres_per_second();
    let running = body.running_speed().metres_per_second();
    assert!(within(walking, 1.5, 0.05), "walks about 1.5 m/s: {walking}");
    assert!(within(running, 3.0, 0.05), "runs about 3 m/s: {running}");
    assert!(
        within(body.strength().newtons(), 500.0, 0.05),
        "pushes about 500 N"
    );
    assert!(
        within(body.turn_rate().turns_per_second(), 1.0, 0.05),
        "turns about once a second"
    );
}

#[test]
fn the_character_still_takes_the_steps() {
    let ContentParts { body, senses, .. } = parts();
    let physique = Physique::of(&body, senses);
    let step = physique.capsule.step_height.metres();
    assert!(step >= 0.5, "it steps the dungeon's 0.5 m steps: {step}");
    assert!(physique.jump_clearance().metres() >= CLEARANCE_MARGIN * step);
}

/// de Leva (1996)'s male segment masses, as shares of the body's, each the sum of the parts the
/// plan splits it into (spec 0184, 4.2 point 12).
const DE_LEVA_MALE: [(&str, f64); 10] = [
    ("head and neck", 0.0694),
    ("upper trunk", 0.1596),
    ("middle trunk", 0.1633),
    ("lower trunk", 0.1117),
    ("upper arm", 0.0271),
    ("forearm", 0.0162),
    ("hand", 0.0061),
    ("thigh", 0.1416),
    ("shank", 0.0433),
    ("foot", 0.0137),
];

fn segment(name: &str) -> Vec<Role> {
    let left = Side::Left;
    match name {
        "head and neck" => vec![Role::Head, Role::Neck],
        "upper trunk" => vec![
            Role::UpperChest,
            Role::LowerChest,
            Role::Collarbone(Side::Left),
            Role::Collarbone(Side::Right),
        ],
        "middle trunk" => vec![Role::Abdomen],
        "lower trunk" => vec![Role::Pelvis],
        "upper arm" => vec![Role::UpperArm(left)],
        "forearm" => vec![Role::Forearm(left)],
        "hand" => vec![Role::Hand(left)],
        "thigh" => vec![Role::Thigh(left)],
        "shank" => vec![Role::Shin(left)],
        "foot" => vec![Role::Foot(left), Role::Toes(left)],
        other => panic!("{other} is no segment"),
    }
}

#[test]
fn the_splits_sum_back() {
    let plan = parts().body_plan;
    let mass = Mass::from_kilograms(80.0).expect("a mass");
    let male = plan
        .build("male", distance(1.8), mass, &[])
        .expect("the male preset builds");
    for (name, share) in DE_LEVA_MALE {
        let weighed: f64 = segment(name)
            .into_iter()
            .map(|role| {
                let part = male.part(role).expect("the biped has the part");
                male.mass_of(part).expect("weighed").kilograms()
            })
            .sum();
        assert!(
            (weighed - share * 80.0).abs() <= 1e-6,
            "{name}: its parts weigh {weighed} kg, de Leva's share {} kg",
            share * 80.0
        );
    }
}

#[test]
fn both_presets_build() {
    let plan = parts().body_plan;
    let mass = Mass::from_kilograms(70.0).expect("a mass");
    let (male, female) = (
        plan.build("male", distance(1.7), mass, &[])
            .expect("male builds"),
        plan.build("female", distance(1.7), mass, &[])
            .expect("female builds"),
    );
    let share = |body: &anatomy::Body, role| {
        body.mass_of(body.part(role).expect("a part"))
            .expect("weighed")
            .kilograms()
            / 70.0
    };
    assert!(
        share(&female, Role::Pelvis) > share(&male, Role::Pelvis),
        "the female preset's pelvis carries more of its mass"
    );
    assert!(
        plan.build("male", distance(1.7), mass, &[(Slider::LegMuscle, 9.0)])
            .is_err(),
        "a slider out of its range is refused"
    );
}
