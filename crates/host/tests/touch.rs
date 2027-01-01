//! Spec 0130, 3b.2 R7: the session sends what the character's body felt, as patches
//! (`specs/0130-the-stone-thats-soft.md`, Decision 0130-3).
//!
//! Written before the implementation. A soil floor (hardness 0.5) with its top at 0 m, and
//! a rock wall (6) 2 m high from x = 2 m to 3 m. The character stands at the origin, 0.25 m
//! round, with a touch of 4 bands: soil feels band 0, [0, 2.5); rock band 2, [5, 7.5).
//! 3b.3b R25: the session sends looks and stretches, and changes them as their readings
//! change. Both appearances look rough and hard; the character knows nothing, unless a test
//! gives it a kind.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::num::NonZeroU16;
use std::time::Duration;

use api::{Command, Session, Update};
use form::Property;
use form::{Bands, Feature};
use game_sim::materials::{
    Appearance, Fraction, Hardness, MaterialEntry, MaterialId, Materials, SrgbColour, Substance,
};
use game_sim::{
    terrain::Terrain,
    world::{Acuity, EntityId, SenseAbility, SpawnError, Trial, World},
};
use host::PlaySession;
use observation::SenseKind;
use perception::{Knowledge, Range, TaughtKind};
use quantities::{
    motion::Mass,
    spatial::{Direction, WorldBounds, WorldCoordinate, WorldDistance, WorldPosition},
};
use view::{Belief, BeliefContent};

/// Advanced in steps no longer than the session's cap.
const STEP: Duration = Duration::from_millis(100);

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

fn material(label: &str) -> MaterialId {
    materials()
        .material_named(label)
        .expect("the test materials have it")
}

fn at(x: f64, y: f64, z: f64) -> WorldPosition {
    let coordinate =
        |metres| WorldCoordinate::from_metres(metres).expect("test value is a coordinate");
    WorldPosition::new(coordinate(x), coordinate(y), coordinate(z))
}

fn distance(metres: f64) -> WorldDistance {
    WorldDistance::from_metres(metres).expect("test value is a distance")
}

fn fill(terrain: &mut Terrain, min: (f64, f64, f64), max: (f64, f64, f64), label: &str) {
    let region = WorldBounds::new(at(min.0, min.1, min.2), at(max.0, max.1, max.2))
        .expect("test bounds are ordered");
    terrain
        .fill(region, material(label))
        .expect("test fills have volume");
}

fn session() -> PlaySession {
    session_knowing(Knowledge::default())
}

/// The session, its character knowing `knowledge`.
fn session_knowing(knowledge: Knowledge) -> PlaySession {
    let mut terrain = Terrain::new(distance(0.25)).expect("test spacing is valid");
    fill(
        &mut terrain,
        (-10.0, -10.0, -1.0),
        (10.0, 10.0, 0.0),
        "soil",
    );
    fill(&mut terrain, (2.0, -3.0, 0.0), (3.0, 3.0, 2.0), "rock");
    let mut world = World::new(terrain, materials());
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
        unweighted(&mut world, at(0.0, 0.0, 0.0), senses).expect("the origin has ground");
    PlaySession::new(world, character, knowledge).expect("the character is a creature")
}

/// Each patch an update adds: how it felt, and whether it stood out.
fn patches_added(updates: &[Update]) -> Vec<(Vec<Feature>, bool)> {
    updates
        .iter()
        .filter_map(|update| match update {
            Update::Add(belief) => match &belief.content {
                BeliefContent::Patch {
                    reading, stood_out, ..
                } => Some((
                    // Its hardness as felt: what these tests check (3b.3a adds texture after
                    // it, and 3b.3b the look's beside it).
                    reading
                        .features
                        .iter()
                        .filter(|known| known.by.contains(&SenseKind::Touch))
                        .map(|known| known.feature)
                        .filter(|feature| matches!(feature, Feature::Banded(Property::Hardness, _)))
                        .collect(),
                    *stood_out,
                )),
                BeliefContent::Presence { .. }
                | BeliefContent::Place(_)
                | BeliefContent::Look { .. } => None,
            },
            Update::Change(_)
            | Update::Remove(_)
            | Update::Development(_)
            | Update::Pose { .. } => None,
        })
        .collect()
}

/// Bands `from` up to `to` of `of`, as touch reports them.
fn band(from: u16, to: u16, of: u16) -> Vec<Feature> {
    let of = NonZeroU16::new(of).expect("test count is not zero");
    vec![Feature::Banded(
        Property::Hardness,
        Bands::new(from, to, of).expect("test bands are within their count"),
    )]
}

/// Advances `session` by `seconds`, in steps, and gathers every update on the way.
fn run(session: &mut PlaySession, seconds: u32) -> Vec<Update> {
    let mut updates = Vec::new();
    for _ in 0..seconds * 10 {
        session.advance(STEP);
        updates.extend(session.updates());
    }
    updates
}

#[test]
fn the_ground_underfoot_is_felt_at_once() {
    let mut session = session();

    let first = session.updates();

    assert_eq!(
        patches_added(&first),
        vec![(band(0, 1, 4), true)],
        "the soil underfoot, the first thing felt"
    );
}

#[test]
fn standing_still_adds_nothing() {
    let mut session = session();
    session.updates();

    let later = run(&mut session, 2);

    assert_eq!(patches_added(&later), Vec::new());
}

#[test]
fn walking_into_a_wall_is_felt() {
    let mut session = session();
    session.updates();
    let east = Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction");

    session.command(Command::Move(east));
    let walked = run(&mut session, 3);

    let patches = patches_added(&walked);
    assert!(
        patches.contains(&(band(2, 3, 4), true)),
        "the rock wall is felt, and stands out from the soil: {patches:?}"
    );
    assert!(
        patches
            .iter()
            .all(|(features, stood_out)| features != &band(0, 1, 4) || !stood_out),
        "new soil underfoot feels like the soil before it: {patches:?}"
    );
}

// 3b.3b R25: the session sends looks and stretches.

/// Ground: it looks rough, and feels soft (hardness 0 to 2.5) as well; soil feels like it,
/// rock doesn't.
fn knowing_ground() -> Knowledge {
    let range = |from, to| Range::new(from, to).expect("test range rises within the scale");
    Knowledge::new(vec![TaughtKind {
        label: "ground".to_owned(),
        name: "ground".to_owned(),
        kind_of: None,
        ranges: vec![(Property::Roughness, range(0.5, 1.0))],
        by_sense: vec![(SenseKind::Touch, Property::Hardness, range(0.0, 0.25))],
    }])
    .expect("the test kind is knowable")
}

/// The beliefs `updates` add, or change, that `chosen` picks.
fn sent(updates: &[Update], adds: bool, chosen: fn(&Belief) -> bool) -> Vec<&Belief> {
    updates
        .iter()
        .filter_map(|update| match update {
            Update::Add(belief) if adds => Some(belief),
            Update::Change(belief) if !adds => Some(belief),
            Update::Add(_)
            | Update::Change(_)
            | Update::Remove(_)
            | Update::Development(_)
            | Update::Pose { .. } => None,
        })
        .filter(|belief| chosen(belief))
        .collect()
}

fn a_look(belief: &Belief) -> bool {
    matches!(belief.content, BeliefContent::Look { .. })
}

/// The readings of the looks `updates` add, or change.
fn look_readings(updates: &[Update], adds: bool) -> Vec<&view::Reading> {
    sent(updates, adds, a_look)
        .into_iter()
        .filter_map(|belief| match &belief.content {
            BeliefContent::Look { reading, .. } => Some(reading),
            _ => None,
        })
        .collect()
}

/// The names of the kinds touch found `readings` to be, after sight, `None` for an unnamed
/// kind.
fn felt(readings: &[&view::Reading]) -> Vec<Option<String>> {
    readings
        .iter()
        .filter_map(|reading| reading.found.get(&SenseKind::Touch))
        .map(|kind| kind.name.clone())
        .collect()
}

/// Whether sight takes `reading` to be the kind named `name`.
fn seen_as(reading: &view::Reading, name: &str) -> bool {
    reading.guess.as_ref().is_some_and(|guess| {
        guess.by == SenseKind::Sight && guess.kind.name.as_deref() == Some(name)
    })
}

#[test]
fn the_session_sends_looks_and_their_changes() {
    let mut session = session_knowing(knowing_ground());

    let first = session.updates();
    let looks = look_readings(&first, true);
    assert_eq!(looks.len(), 2, "earth and grey stone");
    assert_eq!(
        patches_added(&first),
        vec![(band(0, 1, 4), false)],
        "as expected"
    );
    assert_eq!(
        felt(&looks),
        [Some("ground".to_owned())],
        "the floor's look, as the ground underfoot felt (Decision 0130-10)"
    );

    let east = Direction::from_components(1.0, 0.0, 0.0).expect("test value is a direction");
    session.command(Command::Move(east));
    let walked = run(&mut session, 3);

    // Ground had no broader kind, so the surprise formed one over it and the kind it taught:
    // both looks change, and the rock's, still ground by sight, is felt as the kind it taught.
    let readings = look_readings(&walked, false);
    assert_eq!(readings.len(), 2, "earth's look and the rock's");
    assert!(
        readings.iter().all(|reading| reading.broader.is_some()),
        "each now under the kind formed over ground"
    );
    assert_eq!(
        felt(&readings),
        [Some("ground".to_owned()), None],
        "the floor's look as before; the rock's as the wall felt"
    );
    assert!(
        readings.iter().all(|reading| seen_as(reading, "ground")),
        "both still ground by sight"
    );
    assert!(
        patches_added(&walked).contains(&(band(2, 3, 4), true)),
        "the rock surprised"
    );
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
