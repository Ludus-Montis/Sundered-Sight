//! Spec 0006, 3a.4 R7: the session sends terrain once, and what changes
//! (`specs/0006-the-split.md`).
//!
//! Written before the implementation. The world is spec 0003's dungeon room at 0.25 m: a
//! soil floor 10 m by 8 m with its top at 0 m, rock walls 1 m thick rising to 2 m, two rock
//! steps (0.5 m and 1 m) in the corner at high x and low y, and a raised soil bed 0.25 m high.
//! The character stands in the corridor at (2.5, 2.5). Tops on sample points are exact; they
//! are compared within `TOLERANCE`.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::materials::{Appearance, Hardness, MaterialEntry, Materials, SrgbColour};
use std::{sync::Arc, time::Duration};

use api::{Command, Session, Update};
use form::{Look, PlaceForm, RegionIndex, SampledVolume};
use game_sim::{
    terrain::Terrain,
    world::{Physique, World},
};
use host::PlaySession;
use quantities::{
    motion::Speed,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use view::{Belief, BeliefContent};

/// The materials these tests fill with, soil and rock, from one table (spec 0130, 3b.1 R2);
/// appearances under the game's own labels, as the stand-in looks find them (R7).
fn materials() -> Materials {
    let appearance = |red, green, blue| Appearance {
        colour: SrgbColour { red, green, blue },
    };
    let entry = |scale, appearance: &str| MaterialEntry {
        hardness: Hardness::from_scale(scale).expect("test hardness is on the scale"),
        appearance: appearance.to_owned(),
    };
    Materials::new(
        vec![
            (
                "sundered_sight:earth".to_owned(),
                appearance(0x9e, 0x6b, 0x3d),
            ),
            (
                "sundered_sight:grey_stone".to_owned(),
                appearance(0xc7, 0xc7, 0xbd),
            ),
        ],
        vec![
            ("soil".to_owned(), entry(0.5, "sundered_sight:earth")),
            ("rock".to_owned(), entry(6.0, "sundered_sight:grey_stone")),
        ],
    )
    .expect("the test materials are valid")
}

const TOLERANCE: f64 = 1e-9;
const SECOND: Duration = Duration::from_secs(1);
/// A frame at 60 frames a second.
const FRAME: Duration = Duration::from_micros(16_667);

/// Spec 0003's room, as `(min, max, material)`: corners in metres and the material's label.
const FILLS: [([f64; 3], [f64; 3], &str); 8] = [
    ([0.0, 0.0, -0.5], [10.0, 8.0, 0.0], "soil"),
    ([0.0, 0.0, 0.0], [10.0, 1.0, 2.0], "rock"),
    ([0.0, 7.0, 0.0], [10.0, 8.0, 2.0], "rock"),
    ([0.0, 1.0, 0.0], [1.0, 7.0, 2.0], "rock"),
    ([9.0, 1.0, 0.0], [10.0, 7.0, 2.0], "rock"),
    ([6.0, 1.0, 0.0], [9.0, 4.0, 0.5], "rock"),
    ([7.0, 1.0, 0.0], [9.0, 2.0, 1.0], "rock"),
    ([2.0, 5.0, 0.0], [4.0, 6.0, 0.25], "soil"),
];

fn coordinate(metres: f64) -> WorldCoordinate {
    WorldCoordinate::from_metres(metres).expect("test value is a coordinate")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn room() -> World {
    let materials = materials();
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    for ([x0, y0, z0], [x1, y1, z1], label) in FILLS {
        let material = materials.material_named(label).expect("a test material");
        let bounds = WorldBounds::new(at(x0, y0, z0), at(x1, y1, z1))
            .expect("the room's fills have ordered corners");
        terrain
            .fill(bounds, material)
            .expect("test fills have volume");
    }
    World::new(terrain, materials)
}

/// A session driving a character standing in the room's corridor.
fn session() -> PlaySession {
    let mut world = room();
    let physique = Physique {
        height: distance(1.8),
        step_height: distance(0.5),
        walking_speed: Speed::from_metres_per_second(1.5).expect("test value is a speed"),
    };
    let character = world
        .spawn_creature(at(2.5, 2.5, 0.0), physique)
        .expect("the floor is within reach");
    PlaySession::new(world, character).expect("the character is a creature")
}

fn east() -> Command {
    Command::Move(Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction"))
}

fn belief(update: &Update) -> Option<&Belief> {
    match update {
        Update::Add(belief) | Update::Change(belief) => Some(belief),
        Update::Remove(_) => None,
    }
}

/// The region volumes the updates carry.
fn regions_sent(updates: &[Update]) -> Vec<Arc<SampledVolume>> {
    updates
        .iter()
        .filter_map(belief)
        .filter_map(|belief| match &belief.content {
            BeliefContent::Place(PlaceForm::Region(volume)) => Some(Arc::clone(volume)),
            BeliefContent::Presence { .. } => None,
        })
        .collect()
}

/// The highest top, and its look, in the column through `x`, `y`, across every region.
fn highest_top(volumes: &[Arc<SampledVolume>], x: f64, y: f64) -> Option<(f64, Look)> {
    volumes
        .iter()
        .flat_map(|volume| volume.tops())
        .filter(|top| {
            (top.at.x.metres() - x).abs() < TOLERANCE && (top.at.y.metres() - y).abs() < TOLERANCE
        })
        .map(|top| (top.at.z.metres(), top.look))
        .max_by(|a, b| a.0.total_cmp(&b.0))
}

#[test]
fn the_first_updates_add_every_region_of_the_room() {
    let updates = session().updates();

    assert!(updates.iter().all(|u| matches!(u, Update::Add(_))));
    let first = updates
        .first()
        .and_then(belief)
        .expect("something is added");
    assert!(
        matches!(first.content, BeliefContent::Presence { .. }),
        "the character comes first"
    );
    // The room, grown by one sample on its low side so its outer faces at x = 0 and y = 0
    // are seen: 4 × 4 × 2 regions.
    let room = WorldBounds::new(at(-0.25, -0.25, -0.75), at(10.0, 8.0, 2.0)).expect("ordered");
    let sent: Vec<RegionIndex> = regions_sent(&updates).iter().map(|v| v.region()).collect();
    assert_eq!(
        sent,
        RegionIndex::covering(room),
        "every region, once, in order"
    );
    assert_eq!(sent.len(), 32);
}

#[test]
fn an_unchanged_region_is_never_sent_again() {
    let mut session = session();
    session.command(east());
    session.updates();
    // One tick first: before it, the character's two keyframes are both where it spawned, so
    // a frame shows no motion to send.
    session.advance(Duration::from_millis(40));
    session.updates();

    for _ in 0..30 {
        session.advance(FRAME);
        let updates = session.updates();
        assert!(
            regions_sent(&updates).is_empty(),
            "no region again: {updates:?}"
        );
        assert_eq!(
            updates.len(),
            1,
            "the walking character changes every frame"
        );
    }
}

#[test]
fn nothing_unchanged_is_sent_again() {
    let mut session = session();
    session.updates();

    session.advance(SECOND);

    assert_eq!(
        session.updates(),
        [],
        "the character stands still in an unchanged room"
    );
}

#[test]
fn the_regions_sent_have_the_rooms_tops() {
    let volumes = regions_sent(&session().updates());
    let top = |x, y| highest_top(&volumes, x, y).expect("a top in that column");

    for (x, y, height, look, what) in [
        (2.5, 2.5, 0.0, Look::Earthy, "the corridor floor"),
        (6.5, 3.5, 0.5, Look::Stony, "the low step"),
        (7.5, 1.5, 1.0, Look::Stony, "the high step"),
        (3.5, 5.5, 0.25, Look::Earthy, "the raised bed"),
        (0.5, 4.5, 2.0, Look::Stony, "a wall"),
    ] {
        let (found, found_look) = top(x, y);
        assert!(
            (found - height).abs() < TOLERANCE,
            "{what}: {found} m, not {height} m"
        );
        assert_eq!(found_look, look, "{what}");
    }
}
