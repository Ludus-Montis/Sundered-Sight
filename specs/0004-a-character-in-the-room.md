---
status: green (steps 1 and 2; the owner ran the walk on 2026-12-21)
---

# Spec 0004: A character in the room

Roadmap slice 2. A character stands in the room from spec 0003 and walks around it: up
low steps, stopped by walls, ledges and low ceilings. The simulation gains a clock,
entities and its first movement rule. Built on specs 0001 and 0002, and Decisions 0016-1
(simulation time) and 0016-2 (entities and movement that follows the ground).

**Unlocks:** slice 3, the stone that's soft: a character who can walk up to a patch and
touch it.

## Who writes what
As in spec 0002, confirmed by the owner: the agent drafts this spec and the acceptance
tests (`crates/game-sim/tests/time.rs`, `motion.rs` and `world.rs`); the owner writes the
production code. The Bevy wiring that makes it
playable is throwaway, like spec 0003's adapter; who writes it is also the owner's call.

## Steps
The owner split this spec into two PRs on 2026-12-19, each ending in something to see.
The second is stacked on the first and merged after it.

| Step | PR | Requirements | In the spike |
|---|---|---|---|
| **1. The character stands in the room** | #16 | R1 (time), R4 (speed: a `Physique` holds one), R5 (spawning), except setting an unknown id's intent | Nothing yet: the owner moved the spike wiring to step 2 on 2026-12-19 |
| **2. The character walks** | #37, stacked on #16 | R2 (displacement), R3 (direction), R6–R8 (walking, the ground, determinism), and setting an unknown id's intent | The character drawn on the room's floor, the forest clearing removed; WASD walks it; the world steps 30 times a second |

So step 1 adds `game_sim::time`, `motion::Speed`, and `World` with `new`, `now`, `step`
(which only advances the clock), `spawn_creature` and `position_of`, plus `Physique`,
`EntityId` and `SpawnError`. Step 2 adds `WorldDisplacement`, `Direction`, `Intent`,
`set_intent`, `WorldError` and the movement rule inside `step`.

## Public API the tests assume

### `game_sim::time`
| Item | Shape |
|---|---|
| `TICKS_PER_SECOND: u64` | `30` |
| `SimDuration` | `Copy`, `Debug`, `Eq`, `Ord`; a whole number of ticks |
| `SimDuration::from_ticks(u64)` / `ticks(self) -> u64` | Construct and read back |
| `SimDuration::from_millis(u64) -> SimDuration` | The nearest whole number of ticks; a half rounds up |
| `SimTime` | `Copy`, `Debug`, `Eq`, `Ord`; a point on the simulation's clock |
| `SimTime::START` | Tick zero |
| `SimTime + SimDuration -> SimTime` | Later by that many ticks |

### `game_sim::spatial` (additions)
| Item | Shape |
|---|---|
| `WorldDisplacement` | `Copy`, `Debug`, `PartialEq`; a signed offset in metres on each axis, finite |
| `WorldDisplacement::from_metres(x, y, z: f64) -> Result<_, DisplacementError>` | `DisplacementError::NotFinite` if any part isn't finite |
| `WorldDisplacement::x_metres` / `y_metres` / `z_metres(self) -> f64` | Read the parts back |
| `WorldDisplacement::along(Direction, WorldDistance) -> WorldDisplacement` | That far in that direction |
| `WorldPosition::displaced_by(self, WorldDisplacement) -> Result<WorldPosition, CoordinateError>` | `OutOfRange` past the world limit |
| `WorldPosition::displacement_to(self, other) -> WorldDisplacement` | The offset that takes `self` to `other` |
| `Direction` | `Copy`, `Debug`, `PartialEq`; a unit vector |
| `Direction::from_components(x, y, z: f64) -> Result<Direction, DirectionError>` | Scaled to length one; `DirectionError::Zero`, `NotFinite` |
| `Direction::x` / `y` / `z(self) -> f64` | The unit vector's parts |

### `game_sim::motion`
| Item | Shape |
|---|---|
| `Speed` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`; metres per second, finite, never negative |
| `Speed::from_metres_per_second(f64) -> Result<Speed, SpeedError>` | `SpeedError::NotFinite`, `Negative` |
| `Speed::distance_in(self, SimDuration) -> WorldDistance` | How far that speed goes in that time |

### `game_sim::world`
| Item | Shape |
|---|---|
| `World` | No derives required. Owns the terrain, the clock and the entities |
| `World::new(Terrain) -> World` | Starts at `SimTime::START`, with no entities |
| `World::now(&self) -> SimTime` | The current tick |
| `World::step(&mut self)` | Advances exactly one tick, applying every entity's intent |
| `Physique` | `Copy`, `Debug`; `pub height`, `pub step_height: WorldDistance`, `pub walking_speed: Speed` |
| `World::spawn_creature(&mut self, WorldPosition, Physique) -> Result<EntityId, SpawnError>` | `SpawnError` and `WorldError` are `Debug`, `PartialEq`; `SpawnError::NoGround` |
| `World::position_of(&self, EntityId) -> Option<WorldPosition>` | Its feet; `None` for an unknown id |
| `World::set_intent(&mut self, EntityId, Intent) -> Result<(), WorldError>` | `WorldError::UnknownEntity` |
| `EntityId` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; opaque |

### `game_sim::intent`
| Item | Shape |
|---|---|
| `Intent` | `Copy`, `Debug`, `PartialEq`; `Stand`, `Move(Direction)` |

An intent is what an entity is trying to do, kept until it is replaced. It has its own
module because the world isn't its only party: the player (through `play`, from slice 3)
and later NPC minds produce intents, and the world applies them (`World::set_intent`,
`World::step`). So `world` depends on `intent`, never the reverse (owner, 2026-12-20).

An intent is means-neutral (owner, 2026-12-21): `Move` says which way, not how. The mind
holds goals and turns them into intents; the entity's body and abilities decide how it
moves (walking, for the character here). Goals such as "move to" or "chase", and what a
mind does when blocked, come with the first NPC mind.

`World` replaces nothing yet: the Bevy spike keeps its throwaway adapter (spec 0003) and
reads positions through it until the API split in slice 3.

## Requirements and acceptance criteria
Positions are compared within 1e-9 m, except in the determinism test. Checks stay at least
one grid spacing from a fill's edges, where corners round off (Decision 0005), and every
block is at least a grid spacing thick: a thinner one loses its shape, so a low step
reaches down into the floor. In `world.rs` the grid spacing is 0.5 m and the character is
1.8 m tall, steps up to 0.5 m, and walks at 1.5 m/s (0.05 m a tick). Test names in brackets.

### R1: Time advances in whole ticks, one per step
In `time.rs`, except the first two lines, which are in `world.rs`.
- A new world is at `SimTime::START`. [`a_new_world_starts_at_the_start_of_time`]
- After `n` steps it is at `START + n` ticks. [`each_step_advances_the_world_by_one_tick`]
- There are 30 ticks a second: 1500 ms is 45 ticks. [`there_are_thirty_ticks_a_second`]
- A duration reads back its ticks. [`a_duration_reads_back_its_ticks`]
- A duration in milliseconds becomes the nearest whole tick: 10 ms (0.3 ticks) is 0,
  20 ms is 1. [`milliseconds_become_the_nearest_whole_tick`]
- Half a tick rounds up: 50 ms (1.5 ticks) is 2. [`half_a_tick_rounds_up`]
- Adding durations moves time on by their ticks, and later is greater.
  [`adding_a_duration_moves_time_on_by_its_ticks`, `later_times_are_greater`]
- Time stops at its end rather than overflowing.
  [`time_stops_at_its_end_rather_than_overflowing`]

### R2: A displacement moves a position, and stays within the world
In `motion.rs`.
- It reads back its parts; a non-finite part is rejected.
  [`a_displacement_reads_back_its_parts`, `a_displacement_rejects_parts_that_are_not_finite`]
- A position displaced by (1.5, -2, 0.25) m moves by each part, including in negative
  space. [`displacing_a_position_moves_it_by_each_part`, `displacing_works_in_negative_space`]
- A displacement that would pass the world limit fails with `OutOfRange`.
  [`displacing_past_the_world_limit_fails`]
- The displacement to a position is the offset to it, and following it arrives there.
  [`the_displacement_to_a_position_is_the_offset_to_it`,
  `following_the_displacement_to_a_position_arrives_there`]
- The displacement across the whole world is representable.
  [`the_displacement_across_the_whole_world_is_representable`]
- `along(direction, distance)` goes that far that way.
  [`a_displacement_along_a_direction_goes_that_far_that_way`]

### R3: A direction is a unit vector
In `motion.rs`.
- (0, 2, 0) becomes (0, 1, 0); (3, 4, 0) becomes (0.6, 0.8, 0).
  [`a_direction_is_scaled_to_length_one`]
- Very large parts, whose squares would overflow, still give a unit vector.
  [`a_direction_from_very_large_parts_is_still_a_unit_vector`]
- A zero vector is rejected with `Zero`; a non-finite part with `NotFinite`.
  [`a_zero_vector_has_no_direction`, `a_direction_rejects_parts_that_are_not_finite`]

### R4: A speed covers a distance over time
In `motion.rs`.
- A negative or non-finite speed is rejected.
  [`a_speed_rejects_negative_and_non_finite_values`]
- 3 m/s for 30 ticks covers 3 m; 1.5 m/s for 45 ticks covers 2.25 m.
  [`a_speed_covers_its_distance_over_time`]
- No time, or no speed, covers no distance. [`no_time_or_no_speed_covers_no_distance`]

### R5: A character spawns standing on the ground
In `world.rs`.
- Spawned 0.3 m above a floor (within its step height), it stands on the floor's top.
  [`a_character_spawned_just_above_the_floor_stands_on_it`]
- Spawned 2 m above the floor, or over no ground at all, spawning fails with `NoGround`.
  [`a_character_cannot_spawn_without_ground_within_reach`]
- Two characters get different ids. [`each_character_gets_its_own_id`]
- An unknown id has no position, and setting its intent fails with `UnknownEntity`. The
  tests get one from a second world, relying on ids being deterministic.
  [`an_unknown_id_has_no_position`, `an_unknown_id_cannot_be_given_an_intent`]

### R6: A walking character moves at its speed, and keeps walking until told otherwise
In `world.rs`.
- On flat ground, walking +x for 30 steps moves it 1.5 m along x, with y and elevation
  unchanged. [`a_walking_character_moves_at_its_walking_speed`]
- A character stands still until told to walk.
  [`a_character_stands_still_until_told_to_walk`]
- An intent lasts until it is replaced: walking, then `Stand`, then nothing more moves.
  [`an_intent_lasts_until_it_is_replaced`]
- Only the horizontal part of a direction moves a character, at full walking speed:
  (0.6, 0, 0.8) walks along x at 1.5 m/s; straight up doesn't move it.
  [`only_the_horizontal_part_of_a_direction_moves_a_character`,
  `walking_straight_up_goes_nowhere`]

### R7: The character follows the ground, within its step height and headroom
In `world.rs`. Each feature starts at x = 2 m.
- It walks up a 0.25 m step and stands on its top, and back down to the floor.
  [`a_character_walks_up_a_low_step_and_stands_on_it`,
  `a_character_walks_back_down_a_low_step`]
- A 1 m wall stops it on the floor, short of the face by no more than one tick's travel
  plus one grid spacing. [`a_wall_higher_than_a_step_stops_a_character`]
- A 1 m drop stops it the same way: it never walks off.
  [`a_character_never_walks_off_a_drop_deeper_than_a_step`]
- A ceiling 1.5 m above the floor stops it; one 2.5 m above doesn't.
  [`a_ceiling_lower_than_a_character_stops_it`,
  `a_character_walks_under_a_ceiling_higher_than_itself`]
- Under an overhang whose top (2.25 m) is out of reach, it stays on the floor.
  [`under_an_overhang_out_of_reach_a_character_stays_on_the_floor`]

### R8: The simulation is deterministic
In `world.rs`.
- Two worlds built the same way, given the same intents on the same ticks (a three-leg
  route over a step and into a wall), are at the same time and hold the same position
  after 300 steps, compared exactly. [`the_same_intents_give_the_same_positions`]

## Settled in discussion (2026-12-18)
1. **Real time with pause.** The simulation advances only when `step` is called; turns can
   be added later by the caller stopping until the player decides. The whole world waits,
   never single entities (Decision 0016-1).
2. **30 whole ticks a second**, and no real time inside the simulation: the caller decides
   when to step, never how long a step is. Rules are written as durations, not tick counts
   (Decision 0016-1).
3. **Three new types**: `WorldDisplacement` (Decision 0003 expected it), `Direction` and
   `Speed`. A physics engine, if one comes, works behind them, not in place of them
   (Decision 0016-2).
4. **Entities are ids in a `BTreeMap` behind `World`**; an ECS can replace the inside
   later if its iteration order is deterministic (Decision 0016-2).
5. **Movement follows the ground** with a step height and headroom; drops deeper than the
   step height are refused; no falling, jumping, momentum or sliding yet (Decision 0016-2).
6. **Intents last until replaced.** Click-to-move or turn-based actions would sit on top
   and produce intents.
7. **The forest clearing goes.** Once the room has a character, the clearing and its grid
   player only show the old movement model, and two scenes confuse a run of the spike.
   The Bevy wiring removes them (`src/world/` and its tests).

## In the spike (no tests)
All in step 2 (the owner moved it from step 1 on 2026-12-19, so the throwaway wiring is
written once):
- The spike spawns a character on the room's floor and draws it as a marker over spec
  0003's tiles at its continuous X/Y. The forest clearing goes.
- WASD or the arrow keys set its intent (two keys together walk diagonally; none is
  `Stand`), and the spike calls `World::step` 30 times a second from Bevy's fixed timestep.

It reads positions through spec 0003's throwaway adapter, which is still not the
observation API.

## Showcase moments
What a capture of this slice should show, once the showcase exists (agreed 2026-12-18,
to come as its own step):
- **Still (step 2):** the character standing on the room's floor.
- **Clip (step 2):** it walks east across the floor, climbs the lower and upper steps, then walks
  north into the wall and stops there.
- **The clip plays out this spec's criteria (owner, 2026-12-22):** after play-testing the
  slice, the owner asked the clip to show what the spec drives: standing until told, opposite
  keys cancelling, diagonals, walls stopping it head-on and at an angle (no sliding), and
  walking up and down the soil bed and both steps. Spec 0007 scripts it.

## Movement seams (owner, 2026-12-21)
So that stances (#74) and a physics engine (#51) slot in without rework:
1. **One swap point.** `World::step` only goes through the entities in id order and calls
   one movement function for each. Everything kinematic sits behind that call; a
   physics-backed movement model replaces its inside, and `World`, intents and these tests
   stay (except refusing drops, which changes with falling, #50).
2. **Footing takes the body's current extent.** Where a body can stand is asked with its
   extent right now (height and step height), not by reading `Physique` fields. Stances
   change the extent; a physics engine grows it into a capsule.
3. **Nothing kinematic is public.** Footing, the extent and the movement model stay
   private to `world`.

Spawning and movement share one footing rule: the highest surface within step height,
with headroom for the body's height. So spawning under a ceiling too low for the body
fails too (owner, 2026-12-21). Footing asks the terrain for one column
(`Terrain::column`) and reads both the surfaces and the headroom (`Column::is_clear`)
from it, so the terrain there is read once (owner, 2026-12-21). These map onto a kinematic
character controller's terms (autostep, snap to ground, capsule against the ceiling).

**Creatures, not characters (owner, 2026-12-21).** The world keeps creatures and spawns
them with `spawn_creature`. The player's character is a creature like any other, whose
driver is the player (Decision 0021-2, #76); "character" stays the word for that one.

## Implementation notes (not requirements)
How the tests are met is the owner's choice. A route that fits:
- Each step, in ascending `EntityId` order: work out the horizontal target from the
  intent; among the surfaces at the target's X/Y, take the highest whose elevation is
  within the step height of the character's (up or down); check headroom; move there or
  stay put.
- Headroom: sample upward from just above the new ground to the top of the head, at
  intervals no wider than half a grid spacing. Ground at exactly zero density reads
  solid (Decision 0005), so start a little above it.
- Spawning uses the same "highest surface within reach" rule, measured from the given
  elevation.
- `Direction::from_components` can divide by the largest part before squaring, so very
  large parts don't overflow.
- The agent checked these tests against a throwaway implementation (since deleted); they
  pass with a rule like the one above.
- `TICKS_PER_SECOND` and the rounding in `from_millis` live in one place; `SimTime +
  SimDuration` saturates, so it can't overflow or panic.

## Known limits (accepted for this slice)
- A wall thinner than one tick's travel (about 5 cm at walking pace) could be walked
  through.
- Walking into a wall at an angle stops the character; it doesn't slide along. Lifted by
  Decision 0130-4 point 5 (3b.3a).
- Characters don't block each other.
- Climbing doesn't slow a character; speed is horizontal.

## Out of scope
- Falling, jumping, momentum, a physics engine.
- An observation API, perception or belief: slice 3.
- Pathfinding, click-to-move, turn mode.

## Done when
`cargo test -p game-sim` passes and clippy is clean, the spike shows a character walking
in the room, and this spec's status is `green`.
