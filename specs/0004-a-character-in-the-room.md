---
status: draft
---

# Spec 0004: A character in the room

Roadmap slice 2. A character stands in spec 0003's room and walks around it, over the
floor and up the steps, stopped by the walls. Movement is continuous: the character is
never on a grid cell. The simulation brings its first entities, a fixed-step clock and a
signed displacement (Decision 0003's "a signed displacement type comes with movement").

**Unlocks:** slice 3, the stone that's soft (touching needs a character beside the patch).

## Who writes what
The agent drafts this spec and the acceptance tests (`crates/game-sim/tests/`). The owner
writes the production code, in `game-sim` and in the Bevy spike.

## To settle before the tests (the roadmap's open questions)
Each has a recommendation. The tests follow whatever is chosen; chosen options go in
`docs/decisions/`.

### Q1: How long is a tick?
Time is integer ticks (Decision 0002). The clock advances only when the simulation steps;
frontends step it at the tick rate and draw the latest state.

| Option | For | Against |
|---|---|---|
| **A. 1/20 s (20 ticks a second)** (recommended) | Cheap per tick as perception and AI grow; common for simulation-led games | At walking pace a step is 7.5 cm, so drawing without interpolation looks slightly stepped |
| B. 1/60 s | Matches a typical frame rate; smoothest without interpolation | Three times the work per second for every rule added later |
| C. 1/10 s | Cheapest | Visibly jerky; coarse for collision and, later, physics |

### Q2: What shape is the displacement?
| Option | For | Against |
|---|---|---|
| **A. `WorldDisplacement`: a signed 3D vector, finite and bounded** (recommended) | The point/vector split Decision 0003 expected; one type for any offset | One more type |
| B. Offsets as `WorldCoordinate`s | No new type | Conflates a place with a change of place, which Decision 0003 rejected |

With A, `WorldPosition + WorldDisplacement` returns a `Result`: the sum can leave the
world. Its bound is twice the coordinate limit, so the difference of two positions always
fits.

### Q3: How are entities stored?
| Option | For | Against |
|---|---|---|
| **A. A `BTreeMap<EntityId, Character>` inside `World`** (recommended) | Smallest; ordered, so deterministic; ids never reused | Lookups are O(log n), irrelevant at room scale |
| B. A `Vec` indexed by id | Fast | Indexing is denied in `game-sim`; removal leaves holes or reuses ids |
| C. An ECS crate (`hecs`, `bevy_ecs`) | Scales to many component types | A dependency and a model before a second entity kind exists; `bevy_ecs` blurs the engine boundary |

### Q4: Does movement follow surfaces, or use physics?
| Option | For | Against |
|---|---|---|
| **A. Follow surfaces**: each tick the character moves horizontally, then stands on the surface there, within a step limit (recommended) | Small, testable, deterministic; enough for walking and steps | No falling, jumping or momentum; those come with physics |
| B. Physics now (gravity, velocity, collision; Rapier behind the boundary) | Falling and pushing for free later | Large, and no slice needs it yet (handover §7) |

### Q5: Blocked moves stop, or slide?
| Option | For | Against |
|---|---|---|
| **A. Stop**: a blocked move leaves the character where it was that tick (recommended) | One rule; easy to test | Walking diagonally into a wall sticks |
| B. Slide: if the move is blocked, try its X part alone, then its Y part | Feels better against walls | Two more rules and their tests |

### Q6: Does the forest clearing go?
**Recommended: yes.** Once the room has a character, the clearing and its grid player only
show the old model, and two scenes with two movement models confuse a run of the spike
(as they did after spec 0003). Removing it deletes `src/world/` and its tests. The
alternative is to keep it as a reference until a later slice.

## Public API the tests assume
Written for the recommended options; it changes with the answers above.

| Item | Shape |
|---|---|
| `spatial::WorldDisplacement` | `Debug`, `Clone`, `Copy`, `PartialEq`. `from_metres(x: f64, y: f64, z: f64) -> Result<Self, DisplacementError>`; `x()`, `y()`, `z()` in metres |
| `spatial::DisplacementError` | `Debug`, `PartialEq`; `NotFinite`, `OutOfRange` |
| `WorldPosition::offset_by(self, WorldDisplacement) -> Result<WorldPosition, CoordinateError>` | Each axis added; fails if the result leaves the world |
| `time::Tick` | `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`. `Tick::ZERO`; `count(self) -> u64` |
| `time::TICKS_PER_SECOND: u64` | 20 |
| `world::World` | `new(Terrain) -> World`; `now(&self) -> Tick`; `step(&mut self)` |
| `world::EntityId` | `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord` |
| `World::spawn_character(&mut self, x: WorldCoordinate, y: WorldCoordinate) -> Result<EntityId, WorldError>` | Stands the character on the highest surface at that X/Y |
| `World::position(&self, EntityId) -> Option<WorldPosition>` | Where it stands; `None` for an unknown id |
| `World::walk(&mut self, EntityId, Option<Heading>) -> Result<(), WorldError>` | Walk that way each tick from now on, or stand still with `None` |
| `world::Heading` | `Debug`, `Clone`, `Copy`, `PartialEq`. `from_xy(x: f64, y: f64) -> Option<Heading>`: a horizontal direction, scaled to length one; `None` for zero or non-finite input |
| `world::WorldError` | `Debug`, `PartialEq`; `NoGround`, `UnknownEntity` |

Two rules are fixed numbers, private to the simulation: **walking speed 1.5 m/s** and
**step limit 0.5 m** (the most a character climbs or drops in one tick). The room's steps
rise 0.5 m and its walls 2 m, so the steps are climbable and the walls are not.

## Requirements and acceptance criteria
One test each, in `crates/game-sim/tests/spatial.rs` (R1) and `crates/game-sim/tests/world.rs`
(R2–R5). Terrain is built with `fill` as in spec 0002; checks stay 0.5 m or more from a
fill's sides, clear of the rounding at its edges. Walked distances are compared within
1e-9 m, since 0.075 m a tick isn't exact in binary.

### R1: A displacement moves a position by a signed amount on each axis
- A displacement of (1.5, -2, 0.25) from (1, 1, 1) gives (2.5, -1, 1.25).
  [`a_displacement_offsets_each_axis`]
- A zero displacement leaves a position where it was. [`a_zero_displacement_changes_nothing`]
- NaN or an infinity fails with `NotFinite`; a component beyond twice the coordinate limit
  fails with `OutOfRange`. [`a_displacement_must_be_finite_and_in_range`]
- An offset that leaves the world fails, with the coordinate's error.
  [`an_offset_past_the_world_edge_fails`]

### R2: The clock starts at zero and steps one tick at a time
- A new world is at tick 0; after three steps it is at tick 3. [`the_clock_counts_steps`]
- Two worlds built and stepped the same way hold identical positions.
  [`the_same_steps_give_the_same_world`]

### R3: A character is spawned standing on the ground
- Spawned over flat ground with its top at 0.5 m, the character stands at that X/Y at
  0.5 m. [`a_character_stands_on_the_ground_it_is_spawned_over`]
- Where surfaces stack (a slab over a floor), it stands on the highest.
  [`a_character_spawns_on_the_highest_surface`]
- Spawning where there is no ground fails with `NoGround`.
  [`spawning_over_nothing_fails`]
- Two characters get different ids. [`each_character_has_its_own_id`]
- An unknown id has no position, and `walk` on it fails with `UnknownEntity`.
  [`an_unknown_character_has_no_position`]

### R4: A walking character moves at walking speed over the ground
- Without a heading, stepping leaves it where it stands. [`a_character_without_a_heading_stays_put`]
- Heading east for 20 ticks on flat ground moves it 1.5 m east, at the same elevation.
  [`a_character_walks_a_second_at_walking_speed`]
- Heading north-east (1, 1) moves it 1.5 m in a second too, not √2 times that.
  [`a_diagonal_heading_walks_at_the_same_speed`]
- Setting the heading to `None` stops it at once. [`a_character_stops_when_told`]
- Walking over a gentle slope, its elevation follows the surface.
  [`a_character_follows_the_surface_it_walks_on`]

### R5: The step limit decides what it can climb and drop
- Walking onto a step 0.25 m higher, it stands on the step.
  [`a_character_climbs_a_low_step`]
- A face 1 m higher stops it: it stays where the blocked tick began.
  [`a_tall_face_blocks_a_character`]
- Walking off a step 0.25 m high, it stands on the lower floor.
  [`a_character_steps_down_a_low_step`]
- A drop of 1 m stops it at the edge (no falling until physics).
  [`a_long_drop_blocks_a_character`]
- Walking under a slab, it stays on the floor below: it stands on the highest surface
  within the step limit above it, not on the slab.
  [`a_character_walks_under_an_overhang`]
- Walking where there is no ground stops it. [`a_character_does_not_walk_onto_nothing`]

### R6: The spike shows the character walking (no tests)
The Bevy spike spawns a character on the room's floor and draws it as a marker over the
tiles at its continuous X/Y. WASD or the arrow keys set its heading (two keys together walk
diagonally; none stands still), and the spike steps the world at `TICKS_PER_SECOND`
(Bevy's fixed timestep). It reads positions through the throwaway adapter of spec 0003,
which is still not the observation API; the API arrives in slice 3 (Decision 0006).

## Showcase moments
What a capture of this slice should show, once the showcase exists (proposed alongside
this spec):
- **Still:** the character standing on the room's floor.
- **Clip:** it walks east across the floor, climbs the lower and upper steps, then walks
  north into the wall and stops there.

## Out of scope
- Falling, jumping, momentum and pushing: physics (handover §7).
- A body with a size: the character is a point, so it can stand right against a wall.
- Other entity kinds, creatures, and entities blocking one another.
- Interpolating between ticks in the frontend.
- An observation API or perception: slice 3.

## Known limits
- The step limit is judged per tick, between where a tick starts and where it ends. Fill
  edges round off within one terrain spacing (Decision 0005), so a rise close to the limit
  can pass or fail depending on where a tick lands; the tests use rises well clear of it.
  A probe ahead of the character, a fixed distance whatever the tick, would remove that
  dependence when it matters.

## Done when
`cargo test -p game-sim` passes and `cargo clippy -p game-sim --all-targets -- -D warnings`
is clean, CI's `bevy` job passes, the spike shows the character walking, and this spec's
status is `green`.
