//! Spec 0006, 3a.5 R2: `game` builds the session and hands it over (`specs/0006-the-split.md`).
//! Spec 0130, 3b.1 R4: it builds it from the repository's content (`content/`); 3b.2 R8:
//! walking into its walls is felt; 3b.3a R16: with texture, and sliding along them; 3b.3b
//! R26: the character expects stone and earth, and the chalk teaches its look and no more
//! (Decision 0130-8).
//!
//! Written before the implementation. Fake frontends stand in for the client: each records
//! what the session sends it, and can drive the session, then ends as the test asks. The
//! room is spec 0003's, its tiles' 32 regions as spec 0006 3a.4 sends them; the character
//! spawns at (2.5, 2.5) on its floor and walks 1.5 m/s.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::{
    cell::RefCell,
    error::Error,
    path::{Path, PathBuf},
    rc::Rc,
    time::Duration,
};

use api::{Command, Frontend, FrontendError, Session, Update};
use game::{GameError, play};
use quantities::spatial::{Direction, WorldPosition};
use view::{Belief, BeliefContent, BeliefLocation};

const TOLERANCE: f64 = 1e-9;

/// The repository's content, which the game is played from.
fn content() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")
}

/// What a fake frontend saw: the session's first updates, and those after it drove it.
#[derive(Default)]
struct Seen {
    first: Vec<Update>,
    after_driving: Vec<Update>,
}

/// A fake frontend: records the first updates, then plays `drive` (a command and how long to
/// let it run), records again, and ends with `ending`.
struct Fake {
    seen: Rc<RefCell<Seen>>,
    drive: Option<(Command, Duration)>,
    ending: Result<(), FrontendError>,
}

impl Fake {
    fn quitting(seen: &Rc<RefCell<Seen>>) -> Self {
        Self {
            seen: Rc::clone(seen),
            drive: None,
            ending: Ok(()),
        }
    }
}

impl Frontend for Fake {
    fn run(self: Box<Self>, mut session: Box<dyn Session>) -> Result<(), FrontendError> {
        let first = session.updates();
        self.seen.borrow_mut().first = first;
        if let Some((command, time)) = self.drive {
            session.command(command);
            // In frames no longer than the session's cap, as a real frontend's would be.
            let frame = Duration::from_millis(50);
            let mut left = time;
            while !left.is_zero() {
                let step = left.min(frame);
                session.advance(step);
                left -= step;
            }
            let after = session.updates();
            self.seen.borrow_mut().after_driving = after;
        }
        self.ending
    }
}

fn beliefs(updates: &[Update]) -> impl Iterator<Item = &Belief> {
    updates.iter().filter_map(|update| match update {
        Update::Add(belief) | Update::Change(belief) => Some(belief),
        Update::Remove(_) | Update::Development(_) | Update::Pose { .. } => None,
    })
}

/// Where the one presence the updates carry is believed to be.
fn character(updates: &[Update]) -> WorldPosition {
    let mut presences = beliefs(updates).filter_map(|belief| match belief.content {
        BeliefContent::Presence {
            location: BeliefLocation::At { at, .. },
            ..
        } => Some(at),
        BeliefContent::Place(_) | BeliefContent::Patch { .. } | BeliefContent::Look { .. } => None,
    });
    let at = presences.next().expect("the character is in the updates");
    assert!(
        presences.next().is_none(),
        "the character is alone in the room"
    );
    at
}

#[test]
fn the_frontend_is_given_the_room_and_the_character() {
    let seen = Rc::new(RefCell::new(Seen::default()));

    play(Box::new(Fake::quitting(&seen)), &content()).expect("the game plays and ends");

    let first = &seen.borrow().first;
    assert!(first.iter().all(|update| matches!(
        update,
        // The character's first pose comes with it (spec 0184, 4.2 R25).
        Update::Add(_) | Update::Development(_) | Update::Pose { .. }
    )));
    let mut kinds = beliefs(first).map(|belief| &belief.content);
    assert!(
        matches!(kinds.next(), Some(BeliefContent::Presence { .. })),
        "the character comes first"
    );
    let regions = kinds
        .filter(|content| matches!(content, BeliefContent::Place(_)))
        .count();
    // The dungeon's 4 m regions, its low side grown by a sample (spec 0184, 4.1 point 5): x from
    // -0.25 m to 42 m is 12 of them, y from -2.25 m to 10 m is 4, z from -2 m to 2 m is 2.
    assert_eq!(
        regions, 96,
        "every region of the dungeon, its low side grown by a sample"
    );
}

#[test]
fn the_character_starts_at_the_spawn_point() {
    let seen = Rc::new(RefCell::new(Seen::default()));

    play(Box::new(Fake::quitting(&seen)), &content()).expect("the game plays and ends");

    let at = character(&seen.borrow().first);
    let metres = (at.x.metres(), at.y.metres(), at.z.metres());
    assert!(
        (metres.0 - 2.5).abs() < TOLERANCE
            && (metres.1 - 2.5).abs() < TOLERANCE
            && metres.2.abs() < TOLERANCE,
        "on the room's floor at (2.5, 2.5, 0): {metres:?}"
    );
}

#[test]
fn the_frontend_drives_the_session() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let east = Direction::from_components(1.0, 0.0, 0.0).expect("east is a direction");
    let frontend = Box::new(Fake {
        seen: Rc::clone(&seen),
        drive: Some((Command::Move(east), Duration::from_secs(1))),
        ending: Ok(()),
    });

    play(frontend, &content()).expect("the game plays and ends");

    let seen = seen.borrow();
    let (start, later) = (character(&seen.first), character(&seen.after_driving));
    assert!(later.x > start.x, "it walked east: {start:?} to {later:?}");
    assert!(
        (later.y.metres() - start.y.metres()).abs() < TOLERANCE,
        "and not north"
    );
}

#[test]
fn a_failing_frontend_fails_play() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let failing = Box::new(Fake {
        seen: Rc::clone(&seen),
        drive: None,
        ending: Err(FrontendError::new("no window could be opened")),
    });

    let Err(error @ GameError::Frontend(_)) = play(failing, &content()) else {
        panic!("a frontend's failure is the game's");
    };
    let cause = error.source().expect("the frontend's error is the cause");
    assert!(
        cause.to_string().contains("no window could be opened"),
        "with the frontend's reason: {cause}"
    );
    // What the binary prints when the game fails says why.
    assert!(
        error.to_string().contains("no window could be opened"),
        "the game's error shows the frontend's reason: {error}"
    );
}

#[test]
fn a_frontend_that_ends_ends_play() {
    let seen = Rc::new(RefCell::new(Seen::default()));

    assert!(play(Box::new(Fake::quitting(&seen)), &content()).is_ok());
}

#[test]
fn content_that_does_not_load_fails_play() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let nowhere = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-content-at-all");

    let result = play(Box::new(Fake::quitting(&seen)), &nowhere);

    assert!(
        matches!(result, Err(GameError::Content(_))),
        "the game doesn't start without its content: {result:?}"
    );
    assert!(seen.borrow().first.is_empty(), "no frontend was run");
}

/// Spec 0130, 3b.1 R11: the room is seen by its content's colours (`content/base/`): soil as
/// earth, rock as grey stone, and chalk paler, as white stone (Decision 0130-8).
#[test]
fn the_room_is_seen_by_its_contents_colours() {
    let seen = Rc::new(RefCell::new(Seen::default()));
    play(Box::new(Fake::quitting(&seen)), &content()).expect("the game plays and ends");

    let first = &seen.borrow().first;
    let seen_at = |x: f64, y: f64, z: f64| {
        let metres =
            |m| quantities::spatial::WorldCoordinate::from_metres(m).expect("in the world");
        let at = WorldPosition::new(metres(x), metres(y), metres(z));
        beliefs(first).find_map(|belief| match &belief.content {
            BeliefContent::Place(form::PlaceForm::Region(volume)) => {
                let sample = volume.sample_at(at)?;
                // Colour is the first feature of an entry (3b.3a R14).
                volume.palette().features(sample.entry)?.first().copied()
            }
            BeliefContent::Presence { .. }
            | BeliefContent::Patch { .. }
            | BeliefContent::Look { .. } => None,
        })
    };
    let colour = |srgb| {
        Some(form::Feature::Colour(form::PerceivedColour::from_srgb(
            srgb,
        )))
    };

    assert_eq!(
        seen_at(2.5, 2.5, -0.25),
        colour([0x9e, 0x6b, 0x3d]),
        "the soil floor"
    );
    assert_eq!(
        seen_at(5.0, 7.5, 1.0),
        colour([0xc7, 0xc7, 0xbd]),
        "the rock wall"
    );
    assert_eq!(
        seen_at(3.0, 7.5, 1.0),
        colour([0xec, 0xeb, 0xe4]),
        "the chalk, paler"
    );
}

// Spec 0130, 3b.2 R8: in the room, walking into the walls is felt.

/// What a reading holds as felt: its features touch made out, alone or with sight.
fn felt(reading: &view::Reading) -> Vec<form::Feature> {
    reading
        .features
        .iter()
        .filter(|known| known.by.contains(&form::SenseKind::Touch))
        .map(|known| known.feature)
        .collect()
}

/// The patches that `updates` add on a wall, at least 0.5 m above the floor: how each
/// felt, and whether it stood out.
fn felt_on_walls(updates: &[Update]) -> Vec<(Vec<form::Feature>, bool)> {
    beliefs(updates)
        .filter_map(|belief| match &belief.content {
            BeliefContent::Patch {
                location: BeliefLocation::At { at, .. },
                reading,
                stood_out,
            } if at.z.metres() >= 0.5 => Some((felt(reading), *stood_out)),
            BeliefContent::Patch { .. }
            | BeliefContent::Presence { .. }
            | BeliefContent::Place(_)
            | BeliefContent::Look { .. } => None,
        })
        .collect()
}

/// What the walls felt like after walking from the spawn point towards `x`, `y` for 6 s.
fn walk_into_a_wall(x: f64, y: f64) -> Vec<(Vec<form::Feature>, bool)> {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let towards = Direction::from_components(x, y, 0.0).expect("a direction");
    let frontend = Box::new(Fake {
        seen: Rc::clone(&seen),
        drive: Some((Command::Move(towards), Duration::from_secs(6))),
        ending: Ok(()),
    });

    play(frontend, &content()).expect("the game plays and ends");

    let seen = seen.borrow();
    felt_on_walls(&seen.after_driving)
}

/// Bands `from` up to `to` of 4, the character's acuity.
fn of_four(from: u16, to: u16) -> form::Bands {
    let four = std::num::NonZeroU16::new(4).expect("4 is not zero");
    form::Bands::new(from, to, four).expect("bands of 4")
}

/// Chalk as the character feels it: soft, smooth, fine and a little slick (3b.3a settled
/// point 1, at 4 bands).
fn chalk() -> Vec<form::Feature> {
    vec![
        form::Feature::Banded(form::Property::Hardness, of_four(0, 1)),
        form::Feature::Banded(form::Property::Roughness, of_four(1, 2)),
        form::Feature::Banded(form::Property::Coarseness, of_four(0, 1)),
        form::Feature::Banded(form::Property::Slipperiness, of_four(1, 2)),
    ]
}

/// Rock as the character feels it: hard, rough, fine and grippy.
fn rock() -> Vec<form::Feature> {
    vec![
        form::Feature::Banded(form::Property::Hardness, of_four(2, 3)),
        form::Feature::Banded(form::Property::Roughness, of_four(2, 3)),
        form::Feature::Banded(form::Property::Coarseness, of_four(1, 2)),
        form::Feature::Banded(form::Property::Slipperiness, of_four(0, 1)),
    ]
}

#[test]
fn only_the_chalk_stands_out() {
    // 3b.3b R26: grey stone is expected to feel like stone, and earth like earth. The rock
    // and the floor feel as expected; the chalk is softer and smoother than stone.
    assert_eq!(
        walk_into_a_wall(0.0, 1.0),
        vec![(chalk(), true)],
        "north, into the chalk stretch of the north wall"
    );
    assert_eq!(
        walk_into_a_wall(-1.0, 0.0),
        vec![(rock(), false)],
        "west, into the rock of the west wall"
    );
}

/// Where along x each patch on a wall was felt, and how, after walking from the spawn point
/// towards `x`, `y` for `seconds`.
fn patches_along_walls(x: f64, y: f64, seconds: u64) -> Vec<(f64, Vec<form::Feature>)> {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let towards = Direction::from_components(x, y, 0.0).expect("a direction");
    let frontend = Box::new(Fake {
        seen: Rc::clone(&seen),
        drive: Some((Command::Move(towards), Duration::from_secs(seconds))),
        ending: Ok(()),
    });
    play(frontend, &content()).expect("the game plays and ends");

    let seen = seen.borrow();
    beliefs(&seen.after_driving)
        .filter_map(|belief| match &belief.content {
            BeliefContent::Patch {
                location: BeliefLocation::At { at, .. },
                reading,
                ..
            } if at.z.metres() >= 0.5 => Some((at.x.metres(), felt(reading))),
            BeliefContent::Patch { .. }
            | BeliefContent::Presence { .. }
            | BeliefContent::Place(_)
            | BeliefContent::Look { .. } => None,
        })
        .collect()
}

#[test]
fn sliding_along_the_north_wall_feels_it() {
    // From (2.5, 2.5), a little east of north: it meets the chalk at about x = 3.4 m within
    // 3 s, then slides east along the wall at about 0.3 m/s, past the chalk's end at 4 m.
    let patches = patches_along_walls(0.2, 1.0, 12);

    assert!(
        patches.len() >= 3,
        "patch after patch along the wall: {patches:?}"
    );
    assert!(
        patches.windows(2).all(|pair| pair[0].0 < pair[1].0),
        "each farther east than the last: {patches:?}"
    );
    assert!(
        patches
            .iter()
            .any(|(x, features)| *x < 4.0 && *features == chalk()),
        "the chalk felt soft: {patches:?}"
    );
    assert!(
        patches
            .iter()
            .any(|(x, features)| *x > 4.0 && *features == rock()),
        "then the rock felt hard: {patches:?}"
    );
}

// 3b.3b R26: touching the chalk leaves the stone in doubt.

/// Every belief the session last sent, by id: the first updates, then those after driving.
fn held_after(seen: &Seen) -> Vec<Belief> {
    let mut held = std::collections::BTreeMap::new();
    for update in seen.first.iter().chain(&seen.after_driving) {
        match update {
            Update::Add(belief) | Update::Change(belief) => {
                held.insert(belief.id, belief.clone());
            }
            Update::Remove(id) => {
                held.remove(id);
            }
            Update::Development(_) | Update::Pose { .. } => {}
        }
    }
    held.into_values().collect()
}

/// A kind's name, `None` for an unnamed kind; the outer `None` where there is no kind.
type Named = Option<Option<String>>;

/// What a reading is guessed as by sight, and what touch found it to be (Decision 0130-11).
fn guessed_and_felt(reading: &view::Reading) -> (Named, Named) {
    let guess = reading.guess.as_ref().map(|guess| {
        assert_eq!(guess.by, form::SenseKind::Sight, "{guess:?}");
        guess.kind.name.clone()
    });
    assert!(
        reading
            .found
            .keys()
            .all(|&sense| sense == form::SenseKind::Touch),
        "{:?}",
        reading.found
    );
    let felt = reading
        .found
        .get(&form::SenseKind::Touch)
        .map(|kind| kind.name.clone());
    (guess, felt)
}

/// Every belief held after walking from the spawn point north into the chalk for 6 s.
fn held_after_touching_the_chalk() -> Vec<Belief> {
    let seen = Rc::new(RefCell::new(Seen::default()));
    let north = Direction::from_components(0.0, 1.0, 0.0).expect("a direction");
    let frontend = Box::new(Fake {
        seen: Rc::clone(&seen),
        drive: Some((Command::Move(north), Duration::from_secs(6))),
        ending: Ok(()),
    });
    play(frontend, &content()).expect("the game plays and ends");
    held_after(&seen.borrow())
}

/// The first reading of a belief `chosen` picks.
fn read(held: &[Belief], chosen: impl Fn(&BeliefContent) -> bool) -> &view::Reading {
    held.iter()
        .filter(|belief| chosen(&belief.content))
        .find_map(|belief| match &belief.content {
            BeliefContent::Patch { reading, .. } | BeliefContent::Look { reading, .. } => {
                Some(reading)
            }
            BeliefContent::Presence { .. } | BeliefContent::Place(_) => None,
        })
        .expect("a belief so chosen")
}

/// The reading of the look whose colour is `srgb`.
fn look_of(held: &[Belief], srgb: [u8; 3]) -> &view::Reading {
    let colour = form::Feature::Colour(form::PerceivedColour::from_srgb(srgb));
    read(
        held,
        move |content| matches!(content, BeliefContent::Look { features, .. } if features.first() == Some(&colour)),
    )
}

/// The names of what else `reading` could be, `None` for an unnamed kind.
fn names(reading: &view::Reading) -> Vec<Option<String>> {
    reading
        .others
        .iter()
        .map(|kind| kind.name.clone())
        .collect()
}

#[test]
fn touching_the_chalk_teaches_its_look_and_no_more() {
    let stone = || Some(Some("stone".to_owned()));
    let held = held_after_touching_the_chalk();
    let white = look_of(&held, [0xec, 0xeb, 0xe4]);
    assert_eq!(
        guessed_and_felt(white),
        (stone(), Some(None)),
        "white stone by sight, felt as the kind the chalk taught (Decision 0130-10)"
    );
    assert!(names(white).is_empty());
    let grey = look_of(&held, [0xc7, 0xc7, 0xbd]);
    assert_eq!(guessed_and_felt(grey), (stone(), None));
    assert!(
        names(grey).is_empty(),
        "the rock's look learned nothing from the chalk's"
    );

    let chalk_patch = read(
        &held,
        |content| matches!(content, BeliefContent::Patch { reading, .. } if felt(reading) == chalk()),
    );
    assert_eq!(guessed_and_felt(chalk_patch), (stone(), Some(None)));
}
