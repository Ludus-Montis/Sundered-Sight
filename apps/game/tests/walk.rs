//! Spec 0006, 3a.5 R5: the walk is right in the world (`specs/0006-the-split.md`).
//! Spec 0130, 3b.1 R4: the world, spawn point and body come from the repository's content;
//! 3b.3a R12: a wall met at an angle is slid along.
//!
//! Written before the implementation. `game`'s room, spawn point and body build a world that
//! the tests walk a tick at a time with intents they write, checking spec 0004's rules
//! against the world itself. The room (spec 0003): rock walls with their faces at x = 1 and
//! 9 m, y = 1 and 7 m; a soil bed 0.25 m high over x 2–4 m, y 5–6 m; a lower step 0.5 m high
//! over x 6–9 m, y 1–4 m, and an upper step 1 m high over x 7–9 m, y 1–2 m. The character
//! spawns at (2.5, 2.5) on the floor and walks 0.05 m a tick.
#![expect(
    clippy::expect_used,
    reason = "test helpers fail the test on invalid fixtures"
)]

use std::path::Path;

use game::{Content, ContentParts};
use game_sim::{
    intent::Intent,
    world::{EntityId, World},
};
use quantities::spatial::{Direction, WorldCoordinate, WorldPosition};

const TOLERANCE: f64 = 1e-9;

/// The most the character walks in a tick: R23's fastest walk, 1.5 m/s and 5% (spec 0184,
/// 4.2), for 1/30 s.
const MOST_TICK_TRAVEL: f64 = 1.575 / 30.0;

/// The character in `game`'s world, walked a tick at a time.
struct Walker {
    world: World,
    me: EntityId,
}

impl Walker {
    /// The dungeon's world, with the character at the entry's starting point.
    fn in_the_room() -> Self {
        let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        let ContentParts {
            mut world,
            spaces,
            body,
            senses,
            ..
        } = Content::load(&content)
            .expect("the repository's content loads")
            .into_parts();
        let entry = *spaces.get("entry").expect("the dungeon has an entry");
        let me = world
            .spawn_creature(entry, body, senses)
            .expect("the character spawns on the floor");
        Self { world, me }
    }

    /// Where the character is, in metres from the world's origin.
    /// How far the character walks in a tick: its body's walking speed for 1/30 s.
    fn tick_travel(&self) -> f64 {
        let physique = self
            .world
            .physique_of(self.me)
            .expect("the character exists");
        physique.walking_speed.metres_per_second() / 30.0
    }

    fn at(&self) -> (f64, f64, f64) {
        let zero = WorldCoordinate::from_metres(0.0).expect("zero is in the world");
        let origin = WorldPosition::new(zero, zero, zero);
        let position = self
            .world
            .position_of(self.me)
            .expect("the character exists");
        let offset = origin.displacement_to(position);
        (offset.x_metres(), offset.y_metres(), offset.z_metres())
    }

    /// Walks towards (`east`, `north`) for `ticks`, and returns where it is after each.
    fn walk(&mut self, east: f64, north: f64, ticks: usize) -> Vec<(f64, f64, f64)> {
        let direction = Direction::from_components(east, north, 0.0).expect("a direction");
        self.world
            .set_intent(self.me, Intent::Move(direction))
            .expect("the character exists");
        (0..ticks)
            .map(|_| {
                self.world.step();
                self.at()
            })
            .collect()
    }
}

/// No further from a wall's face than a tick's travel and a grid spacing (spec 0004 R7).
fn against(face: f64, at: f64) -> bool {
    (face - at).abs() <= MOST_TICK_TRAVEL + 0.25 + TOLERANCE
}

/// The heights a path stood at, in millimetres, each once per stretch at it.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the room's heights are a few metres"
)]
fn levels(path: &[(f64, f64, f64)]) -> Vec<i64> {
    let mut levels: Vec<i64> = path
        .iter()
        .map(|&(_, _, z)| (z * 1000.0).round() as i64)
        .collect();
    levels.dedup();
    levels
}

/// How many of a path's last positions are the same, the last included.
fn standing_for(path: &[(f64, f64, f64)]) -> usize {
    let last = path.last().copied().expect("the path has a position");
    path.iter()
        .rev()
        .take_while(|&&(x, y, z)| {
            (x - last.0).abs() < TOLERANCE
                && (y - last.1).abs() < TOLERANCE
                && (z - last.2).abs() < TOLERANCE
        })
        .count()
}

/// Spec 0130, 3b.3a R12: a wall met at an angle slides the character along it, as Decision
/// 0130-4 point 5 has it, lifting spec 0004's known limit that it stopped dead.
#[test]
fn a_wall_slides_the_character_along_it() {
    let mut walker = Walker::in_the_room();
    // North-west from the spawn point: the west wall comes first, at y = 3.75 m or so, well
    // short of the north wall; then about 65 ticks of sliding north at cos 45° of the pace.
    let path = walker.walk(-1.0, 1.0, 100);
    let end = path.last().copied().expect("it walked");
    assert!(against(1.0, end.0), "against the west wall at {end:?}");
    assert!(
        (5.0..7.0).contains(&end.1),
        "slid north along it, short of the north wall, to {end:?}"
    );
    assert_eq!(standing_for(&path), 1, "still moving at the end");
}

#[test]
fn a_diagonal_walks_at_walking_speed() {
    let mut walker = Walker::in_the_room();
    // Up to speed first: 80 kg on about 500 N reaches its walk in about a quarter of a second
    // (spec 0184, 4.1 point 8).
    walker.walk(1.0, 1.0, 10);
    let start = walker.at();
    let path = walker.walk(1.0, 1.0, 20);
    let end = path.last().copied().expect("it walked");
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    assert!((dx - dy).abs() < TOLERANCE, "it moved ({dx}, {dy})");
    let distance = dx.hypot(dy);
    assert!(
        (distance - walker.tick_travel() * 20.0).abs() < TOLERANCE,
        "it walked {distance} m in 20 ticks"
    );
}

#[test]
fn the_character_walks_over_the_soil_bed() {
    let mut walker = Walker::in_the_room();
    // North from the spawn point, across the bed, to the north wall.
    let path = walker.walk(0.0, 1.0, 120);
    assert_eq!(levels(&path), [0, 250, 0], "over the soil bed");
    let end = path.last().copied().expect("it walked");
    assert!(against(7.0, end.1), "against the north wall at {end:?}");
}

#[test]
fn the_character_climbs_both_steps_and_back_down() {
    let mut walker = Walker::in_the_room();
    // East onto the lower step, to the east wall; south onto the upper step, to the south
    // wall; then west, down both steps.
    let east = walker.walk(1.0, 0.0, 140);
    assert_eq!(levels(&east), [0, 500], "up the lower step");
    let south = walker.walk(0.0, -1.0, 40);
    assert_eq!(levels(&south), [500, 1000], "up the upper step");
    let top = south.last().copied().expect("it walked");
    assert!(against(1.0, top.1), "against the south wall at {top:?}");
    let west = walker.walk(-1.0, 0.0, 140);
    assert_eq!(levels(&west), [1000, 500, 0], "down both steps");
}
