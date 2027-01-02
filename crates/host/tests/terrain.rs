//! Spec 0006, 3a.4 R7: the session sends terrain once, and what changes
//! (`specs/0006-the-split.md`); spec 0130 (3b.1) R11: the regions sent are seen by colour.
//!
//! Written before the implementation. The world is spec 0003's dungeon room at 0.25 m: a
//! soil floor 10 m by 8 m with its top at 0 m, rock walls 1 m thick rising to 2 m, two rock
//! steps (0.5 m and 1 m) in the corner at high x and low y, and a raised soil bed 0.25 m high.
//! The character stands in the corridor at (2.5, 2.5). Every surface checked lies on a sample
//! point, so a sample below it is solid and one above it is air.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, Materials, SrgbColour, Substance,
};
use std::num::NonZeroU16;
use std::{sync::Arc, time::Duration};

use api::{Command, Session, Update};
use form::{Feature, PerceivedColour, PlaceForm, RegionIndex, SampledVolume};
use game_sim::{
    terrain::Terrain,
    world::{Acuity, EntityId, SenseAbility, SpawnError, Trial, World},
};
use host::PlaySession;
use perception::Knowledge;
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use view::{Belief, BeliefContent};

/// The materials these tests fill with, soil and rock, from one table (spec 0130, 3b.1 R2);
/// appearances under the game's own labels, as the stand-in looks find them (R7).
fn materials() -> Materials {
    let substance = |hardness, roughness, coarseness, slipperiness| Substance {
        hardness: Hardness::from_scale(hardness).expect("test hardness is on the scale"),
        roughness: Fraction::new(roughness).expect("test fraction lies from 0 to 1"),
        coarseness: Fraction::new(coarseness).expect("test fraction lies from 0 to 1"),
        slipperiness: Fraction::new(slipperiness).expect("test fraction lies from 0 to 1"),
    };
    let appearance = |red, green, blue| Appearance {
        colour: SrgbColour { red, green, blue },
        substance: substance(6.0, 0.6, 0.35, 0.15),
    };
    let entry = |scale, appearance: &str| MaterialEntry {
        substance: substance(scale, 0.6, 0.35, 0.15),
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
    let senses = [form::SenseKind::Touch, form::SenseKind::Sight]
        .into_iter()
        .map(|sense| {
            (
                sense,
                SenseAbility {
                    acuity: Acuity::new(NonZeroU16::new(4).expect("4 is not zero")),
                },
            )
        })
        .collect();
    let character =
        unweighted(&mut world, at(2.5, 2.5, 0.0), senses).expect("the floor is within reach");
    PlaySession::new(world, character, Knowledge::default()).expect("the character is a creature")
}

fn east() -> Command {
    Command::Move(Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction"))
}

fn belief(update: &Update) -> Option<&Belief> {
    match update {
        Update::Add(belief) | Update::Change(belief) => Some(belief),
        Update::Remove(_) | Update::Development(_) | Update::Pose { .. } => None,
    }
}

/// The region volumes the updates carry.
fn regions_sent(updates: &[Update]) -> Vec<Arc<SampledVolume>> {
    updates
        .iter()
        .filter_map(belief)
        .filter_map(|belief| match &belief.content {
            BeliefContent::Place(PlaceForm::Region(volume)) => Some(Arc::clone(volume)),
            BeliefContent::Presence { .. }
            | BeliefContent::Patch { .. }
            | BeliefContent::Look { .. } => None,
        })
        .collect()
}

/// Whether the sample at `point` is solid, and what was made out there, from whichever sent
/// region holds it.
fn seen_at(volumes: &[Arc<SampledVolume>], point: WorldPosition) -> (bool, Vec<Feature>) {
    volumes
        .iter()
        .find_map(|volume| {
            let sample = volume.sample_at(point)?;
            // Its colour: what these tests check (3b.3a adds apparent values after it).
            let features = volume
                .palette()
                .features(sample.entry)?
                .iter()
                .filter(|feature| matches!(feature, Feature::Colour(_)))
                .copied()
                .collect();
            Some((sample.distance.is_solid(), features))
        })
        .expect("a region sent holds the point")
}

/// What sight makes out of the room's earth and its grey stone.
fn colour(srgb: [u8; 3]) -> Vec<Feature> {
    vec![Feature::Colour(PerceivedColour::from_srgb(srgb))]
}

#[test]
fn the_first_updates_add_every_region_of_the_room() {
    let updates = session().updates();

    assert!(
        updates
            .iter()
            // The character's first pose comes with it (spec 0184, 4.2 R25).
            .all(|u| matches!(
                u,
                Update::Add(_) | Update::Development(_) | Update::Pose { .. }
            ))
    );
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
        let changes = updates
            .iter()
            .filter(|update| matches!(update, Update::Change(_)))
            .count();
        // Walking also adds new ground felt underfoot (spec 0130, 3b.2), never a region.
        assert_eq!(changes, 1, "the walking character changes every frame");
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
fn the_regions_sent_have_the_rooms_surfaces() {
    // Spec 0006 3a.4 R7's tops, now as samples (spec 0130 R11): solid and seen in its colour a
    // sample below each surface, open air with nothing made out a sample above it.
    let volumes = regions_sent(&session().updates());
    let (earth, stone) = (colour([0x9e, 0x6b, 0x3d]), colour([0xc7, 0xc7, 0xbd]));

    for (x, y, height, looks, what) in [
        (2.5, 2.5, 0.0, &earth, "the corridor floor"),
        (6.5, 3.5, 0.5, &stone, "the low step"),
        (7.5, 1.5, 1.0, &stone, "the high step"),
        (3.5, 5.5, 0.25, &earth, "the raised bed"),
        (0.5, 4.5, 2.0, &stone, "a wall"),
    ] {
        let below = seen_at(&volumes, at(x, y, height - 0.25));
        let above = seen_at(&volumes, at(x, y, height + 0.25));
        assert_eq!(
            below,
            (true, looks.clone()),
            "{what}: solid below, in its colour"
        );
        assert_eq!(
            above,
            (false, Vec::new()),
            "{what}: air above, nothing made out"
        );
    }
}

/// Spawns the repository's biped from content at `at`, 1.8 m tall and 80 kg, sensing with
/// `senses`, walking unweighted, at once, as these rules were written before weight (spec 0184,
/// 4.2; THROWAWAY with the trial).
fn unweighted(
    world: &mut World,
    at: WorldPosition,
    senses: std::collections::BTreeMap<form::SenseKind, SenseAbility>,
) -> Result<EntityId, SpawnError> {
    let body = body_file::biped(
        WorldDistance::from_metres(1.8).expect("test value is a distance"),
        Mass::from_kilograms(80.0).expect("test value is a mass"),
        &[],
    )
    .expect("the repository's biped builds");
    let id = world.spawn_creature(at, body, senses)?;
    world
        .set_trial(
            id,
            Trial {
                weighted: false,
                ..Trial::default()
            },
        )
        .expect("the creature exists");
    Ok(id)
}
