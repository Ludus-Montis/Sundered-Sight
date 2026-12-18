---
status: draft (behaviour agreed; tests not written yet)
---

# Spec 0004: A character in the room

Roadmap slice 2. A character stands in the room from spec 0003 and walks around it: up
low steps, stopped by walls, ledges and low ceilings. The simulation gains a clock,
entities and its first movement rule. Built on specs 0001 and 0002, and Decisions 0009
(simulation time) and 0010 (entities and movement that follows the ground).

**Unlocks:** slice 3, the stone that's soft: a character who can walk up to a patch and
touch it.

## Who writes what
To confirm with the owner. By default, as in spec 0002: the agent drafts this spec and the
acceptance tests (`crates/game-sim/tests/time.rs`, `motion.rs`, `world.rs`, and additions
to `spatial.rs`); the owner writes the production code. The Bevy wiring that makes it
playable is throwaway, like spec 0003's adapter; who writes it is also the owner's call.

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
| `World::spawn_character(&mut self, WorldPosition, Physique) -> Result<EntityId, SpawnError>` | `SpawnError::NoGround` |
| `World::position_of(&self, EntityId) -> Option<WorldPosition>` | Its feet; `None` for an unknown id |
| `Intent` | `Copy`, `Debug`, `PartialEq`; `Stand`, `Walk(Direction)` |
| `World::set_intent(&mut self, EntityId, Intent) -> Result<(), WorldError>` | `WorldError::UnknownEntity` |
| `EntityId` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; opaque |

`World` replaces nothing yet: the Bevy spike keeps its throwaway adapter (spec 0003) and
reads positions through it until the API split in slice 3.

## Requirements and acceptance criteria
Positions are compared within 1e-9 m; elevations of flat faces exactly (spec 0002 places
them exactly). Checks stay at least one grid spacing from a fill's edges, where corners
round off (Decision 0005). Test names are listed when the tests are written.

### R1: Time advances in whole ticks, one per step
- A new world is at `SimTime::START`; after `n` steps it is at `START + n` ticks.
- There are 30 ticks a second: 1500 ms is 45 ticks.
- A duration in milliseconds becomes the nearest whole tick: 50 ms (1.5 ticks) is 2;
  10 ms (0.3 ticks) is 0.

### R2: A displacement moves a position, and stays within the world
- A non-finite part is rejected.
- A position displaced by (1.5, -2, 0.25) m lands there, including from negative space.
- A displacement that would pass the world limit fails with `OutOfRange`.
- `a.displaced_by(a.displacement_to(b))` is `b`.
- `along(direction, distance)` has that length and points that way.

### R3: A direction is a unit vector
- (0, 2, 0) becomes (0, 1, 0); (3, 4, 0) becomes (0.6, 0.8, 0).
- A zero vector is rejected with `Zero`; a non-finite part with `NotFinite`.

### R4: A speed covers a distance over time
- A negative or non-finite speed is rejected.
- 3 m/s for 30 ticks covers 3 m; for 0 ticks, nothing.

### R5: A character spawns standing on the ground
- Spawned above a floor (within its step height), it stands on the floor's top.
- Spawned in a column with no ground within reach, spawning fails with `NoGround`.
- Two characters get different ids; an unknown id has no position.
- Setting an intent for an unknown id fails with `UnknownEntity`.

### R6: A walking character moves at its speed, and keeps walking until told otherwise
- On flat ground, walking +x at 1.5 m/s for 30 steps moves it 1.5 m along x, with y and
  elevation unchanged.
- A standing character doesn't move.
- An intent lasts until it is replaced: walking, then `Stand`, then nothing more moves.
- Only the horizontal part of a direction moves a character, at full walking speed:
  (0.6, 0, 0.8) walks along x at 1.5 m/s; straight up (0, 0, 1) doesn't move it.

### R7: The character follows the ground, within its step height and headroom
With a step height of 0.5 m and a height of 1.8 m:
- It walks up a 0.25 m step and stands on its top; it walks back down to the floor.
- A rise of 1 m (a wall) stops it, short of the wall's face by no more than one tick's
  travel plus one grid spacing.
- A drop of 1 m (a ledge) stops it the same way: it never walks off.
- A ceiling 1.5 m above the floor stops it; a ceiling 2.5 m above the floor doesn't.
- Under an overhang whose top is out of reach, it stays on the floor below.

### R8: The simulation is deterministic
- Two worlds built the same way, given the same intents on the same ticks, hold the same
  positions after 300 steps, compared exactly.

## Settled in discussion (2026-12-18)
1. **Real time with pause.** The simulation advances only when `step` is called; turns can
   be added later by the caller stopping until the player decides. The whole world waits,
   never single entities (Decision 0009).
2. **30 whole ticks a second**, and no real time inside the simulation: the caller decides
   when to step, never how long a step is. Rules are written as durations, not tick counts
   (Decision 0009).
3. **Three new types**: `WorldDisplacement` (Decision 0003 expected it), `Direction` and
   `Speed`. A physics engine, if one comes, works behind them, not in place of them
   (Decision 0010).
4. **Entities are ids in a `BTreeMap` behind `World`**; an ECS can replace the inside
   later if its iteration order is deterministic (Decision 0010).
5. **Movement follows the ground** with a step height and headroom; drops deeper than the
   step height are refused; no falling, jumping, momentum or sliding yet (Decision 0010).
6. **Intents last until replaced.** Click-to-move or turn-based actions would sit on top
   and produce intents.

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
- `TICKS_PER_SECOND` and the rounding in `from_millis` live in one place; `SimTime +
  SimDuration` saturates, so it can't overflow or panic.

## Known limits (accepted for this slice)
- A wall thinner than one tick's travel (about 5 cm at walking pace) could be walked
  through.
- Walking into a wall at an angle stops the character; it doesn't slide along.
- Characters don't block each other.
- Climbing doesn't slow a character; speed is horizontal.

## Out of scope
- Falling, jumping, momentum, a physics engine.
- An observation API, perception or belief: slice 3.
- Pathfinding, click-to-move, turn mode.

## Done when
`cargo test -p game-sim` passes and clippy is clean, the spike shows a character walking
in the room, and this spec's status is `green`.
