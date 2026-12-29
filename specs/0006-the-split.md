---
status: green
---

# Spec 0006: The split

Roadmap step 3a. The same game as spec 0004 (WASD walks a character around spec 0003's
room, up the steps, stopped by walls), now built from the crates of Decision 0020-1 and
driven through the `api::Session` of Decision 0020-2. Perception believes what it sees,
and the client draws only from `updates()`, never from the truth. By the end, the room is
drawn in 3D: each terrain region carries a sampled volume, which `bevy-client` meshes whole, caves
and overhangs included, under a simple third-person camera that orbits the
character (3a.6; Decision 0047 chose Bevy). Spec 0003's throwaway adapter goes, and `bevy-spike` retires into
`bevy-client` and `game`.

**Unlocks:** 3b, the stone that's soft, which adds appearance, touch and knowledge
without changing how the client gets what it draws.

## Who writes what
The agent drafts this spec. Who writes each step's tests and code is the owner's call at
the start of that step.

## How this spec grows
Only choices that affect later work were settled up front (owner, 2026-12-21). Every
other choice is settled at the start of the step it shapes. That step's PR opens with a
docs commit that adds to this spec the choice, the public API its tests assume and its
acceptance criteria, plus a Decision wherever the choice changes an earlier one.

## Steps
One PR each, in this order (owner, 2026-12-21). Each depends on the one before it.
Renaming late means the release and CI tooling change once, and `bevy-client` never
depends on `game-sim`, even for one step.

| Step | What the player sees | New pieces | Removes |
|---|---|---|---|
| **3a.0 This spec** | — | This spec; Decision 0080 (strict rules for headless crates) | — |
| **3a.1 Quantities** | The same game | `crates/quantities`: `game-sim`'s `spatial`, `time` and `Speed`, and the tests that cover them | `game_sim::{spatial, time, motion}` |
| **3a.2 Sight of creatures** | The same game | `crates/observation` (`Observation`, its subject, presence numbers, perceived positions); `crates/senses` (Decision 0086-1), whose sight reports every creature in the room | — |
| **3a.3 The session drives the character** | The same walk, drawn from `updates()`; the keys send commands and the spike calls `advance(elapsed)` | `crates/view` (what the character's view holds), `crates/perception`, `crates/api` (`Session`, commands, updates), `crates/host` (one player's session); a CI check of the crate boundaries | The spike's `Sim` resource and its reads of `World` |
| **3a.4 Terrain from updates** | The same tiles, drawn from terrain-region updates | Sight of terrain as a sampled volume per region; regions in perception and in updates; the client finds each region's top surface | Spec 0003's adapter (`terrain_view/`) |
| **3a.5 Client and game** | The same game, run with `cargo run -p sundered-sight` | `bevy-client` (a library behind `api`), `game` (the headless library that builds the session) and `sundered-sight` (the binary); release, build-key, packaging, CI and showcase tooling follow the new binary | `engines/bevy-spike` |
| **3a.6 The room in 3D** | The room in 3D under a third-person camera that orbits the character; WASD move relative to where it faces; steps, walls and the raised bed show their shape; the character is a 3D marker | A mesh of each region's whole volume (#58, brought forward), a directional light, the orbit camera, and the conversion from the world's Z-up axes to Bevy's | The 2D sprites and their screen maths |

3a.3 to 3a.6 each end in something to run. 3a.1 and 3a.2 change nothing on screen, but the
game still runs, which shows nothing broke.

## Settled
1. **The step order** above (owner, 2026-12-21).
2. **Strict rules for every headless crate** (owner, 2026-12-21; Decision 0080):
   `quantities`, `observation`, `game-sim`, `perception`, `api` and `host` share
   `game-sim`'s lints, size limits, mutation testing, complexity review, pre-commit tests
   and cloud-session builds. `bevy-client` and `game` keep the spike's looser rules. Each
   crate gets them in the PR that creates it.

## Open, settled at the start of each step
Each with the agent's current recommendation, for the owner to accept or change then.

| Step | Choice | Recommendation |
|---|---|---|
| 3a.6 | How one look per sample colours a mesh whose vertices are shared (a 3D mock-up of 3a.4's decisions found per-vertex colour blends soil into rock) | Colour each face by the solid end of its edge: unshared vertices, or a flat look id per face |

## 3a.1 Quantities
`game-sim`'s units and spatial types move into `crates/quantities`, unchanged except for
one new method. The game plays as before.

### Settled at its start (owner, 2026-12-21)
- **Who writes what:** the agent writes the tests, the empty `quantities` crate and its
  tooling (Decision 0080); the owner moves the code and its unit tests.
- **Raising an elevation:** footing raises a position by the body's height with a new
  `WorldCoordinate::raise_by(WorldDistance)`, replacing `offset_by`, which was private to
  `game-sim`. A `WorldDistance` is never negative, so it can only go up. The name is
  imperative, as the owner prefers (2026-12-22), though it returns a new coordinate.
  `lower_by(WorldDistance)` joins it when something first lowers an elevation (falling
  #50, spawning by dropping #57, digging in Step E), so no elevation is ever offset by a
  bare signed number.
- `Point` stays in `game-sim`: it is the terrain's internal maths, not a shared unit.

### Public API the tests assume
| Item | Shape |
|---|---|
| `quantities::spatial` | Everything `game_sim::spatial` exports today: `WorldCoordinate`, `WorldDistance`, `WorldPosition`, `WorldBounds`, `WorldDisplacement`, `Direction` and their errors (spec 0001, spec 0004 R2–R3) |
| `quantities::time` | `TICKS_PER_SECOND`, `SimDuration`, `SimTime` (spec 0004 R1) |
| `quantities::motion` | `Speed`, `SpeedError` (spec 0004 R4) |
| `WorldCoordinate::raise_by(self, WorldDistance) -> Result<WorldCoordinate, CoordinateError>` | That much higher; `OutOfRange` past the world limit |

`game-sim` no longer has `spatial`, `time` or `motion` modules; its own types (`World`,
`Terrain`, `Intent`, …) take the `quantities` types.

### Requirements and acceptance criteria
Test names in brackets.

#### R1: The units keep their behaviour in `quantities`
`quantities/tests/spatial.rs`, `time.rs` and `motion.rs` are `game-sim`'s tests for specs
0001 and 0004 R1–R4, moved unchanged except for their imports.

#### R2: An elevation can be raised by a distance (`quantities/tests/spatial.rs`)
- Raising by a distance adds it, in negative space too: 1.25 m raised by 0.5 m is 1.75 m;
  -1.5 m raised by 2.25 m is 0.75 m. [`raising_a_coordinate_adds_the_distance`]
- Raising by zero leaves it where it was. [`raising_by_zero_changes_nothing`]
- Raising onto the world limit is allowed; past it fails with `OutOfRange`.
  [`raising_onto_the_world_limit_is_allowed`, `raising_past_the_world_limit_fails`]

#### R3: The simulation uses the shared units
`game-sim`'s `tests/world.rs` and `tests/terrain.rs` pass unchanged except for importing
the units from `quantities`.

#### R4: `quantities` follows the headless crates' rules (Decision 0080)
It is a CI area with its own job, a crate cloud sessions may compile, and it is covered by
the size check, mutation testing and pre-commit's tests. The tooling's own tests say so.

### Done when
The tests of `quantities` and `game-sim` pass, clippy is clean, CI's `bevy` job passes
(the spike imports from `quantities`), and the game plays as before.

## 3a.2 Sight of creatures
The character gets eyes. A new `observation` crate holds what a sense reports, and a new
`senses` crate holds the senses, starting with sight, which reports every creature in the
room. `game-sim` only reports its state (Decision 0086-1).
Nothing changes on screen: 3a.3 is where the client starts drawing from it.

### Settled at its start (owner, 2026-12-22)
1. **Who writes what:** as in 3a.1. The agent writes the tests, the empty `observation`
   and `senses` crates and their tooling; the owner writes the code.
2. **Senses live in their own crate, and the caller decides when they run** (owner,
   2026-12-22; Decision 0086-1). `game-sim` is the physical world and reports its state,
   read-only; it owns no senses and no minds. Each observer has its own `Sight`, which
   reads the world without changing it. From 3a.3, `host` runs each tick: `world.step()`,
   then each sense's `observe(&world)` for the character, then hands the observations to
   perception. It builds updates from perception's beliefs when the client asks. Senses
   run once per tick, never per frame, so beliefs don't depend on frame rate. Perception
   never calls a sense: it can depend on neither `game-sim` nor `senses`.
3. **The character sees itself:** sight reports every creature in the room, the observer
   included. Vision cones, peripheral detail, and whether a body sense or touch keeps track
   of one's own body once sight is limited, are #84 (slice 4). First and third person views
   are #85.
4. **The full observation now** (Decision 0021-1): observer, sense, when, subject,
   perceived position with its precision, and features. Features stay empty until 3b.
5. **Presence numbers** (Decision 0086-2, which renames 0021-1's tracking handles): each
   sense of each observer numbers the presences it notices by first notice, in its own
   `Tracker`, and a creature keeps its number while it exists. Sight's presence #0 and
   hearing's presence #0 are unrelated: binding them is perception's work, from evidence
   over time, so the simulation never tells an observer that a sound is a figure it sees.
   In 3a nothing leaves view, so the rule that a creature lost from view gets a new number
   comes with slice 4 (#84).
6. **Where a sense places what it reports is an enum,** `PerceivedPosition`, told apart
   by what is reported, not by which sense reports it: `At` (where, within a precision;
   sight, a primary sense), later `Toward` (a rough bearing; sound, a secondary sense) and
   `Unplaced` (nothing about where; smell at rest, or a tertiary sense such as feeling that
   something evil is near). Only `At` is built now; the others arrive with the first sense
   that reports them. Intensity is a feature. "It was last seen around here" is a belief in
   perception, not an observation.
7. **What is perceived is a presence, a place or an occurrence.** `Subject::Presence` is
   something present that can be followed over time: a creature, an object, a shadow, or
   something only felt. It never says what it is; whether it is a creature, an object or
   someone known is perception's reading, through recognition (Decision 0023-2). `Place`
   (a part of space: terrain in 3a.4, a touched surface in 3b.2) and `Occurrence`
   (something that happens once, such as a window smashing; Decision 0021-1) arrive with
   the first sense that reports them.
8. **When, not "ago":** an observation records the tick it was made on (`when`), so `at`
   only ever means a place. How long ago is derived as now − when by whoever needs it
   (perception, to age beliefs), with `SimTime::since` added when first used. Fading
   happens in four places: signs weather in the world (`game-sim`), signals weaken on the
   way to a sense, memory fades in perception, and the client shows fewer features, never
   a blurred or faded picture (Decision 0023-1).
9. **A `Sense` trait now, written as a template** (owner, 2026-12-23), so no caller is
   written for sight alone and no sense repeats what all senses share. Each sense gives its
   `kind`, its `observer`, and what it makes out (`notice`, a list of `Noticed`: subject,
   position, features). The trait's own `observe` is written once: it checks the observer
   exists, then stamps who, which sense and when onto each thing noticed. The signature may
   change in 3b.2 if touch needs a target.
10. **An unknown observer is an error:** `observe` fails with `WorldError::UnknownEntity`.

### Public API the tests assume

#### `observation`
| Item | Shape |
|---|---|
| `Observation` | `Clone`, `Debug`, `PartialEq`; public fields `observer: ObserverId`, `sense: SenseKind`, `when: SimTime` (stamped by `Sense::observe`) and `noticed: Noticed` (the sense's own part) |
| `Noticed` | `Clone`, `Debug`, `PartialEq`; public fields `subject: Subject`, `position: PerceivedPosition`, `features: Vec<Feature>`: what a sense made out of one thing |
| `ObserverId` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; opaque, made by the simulation |
| `SenseKind` | `Copy`, `Debug`, `Eq`; `Sight` |
| `Subject` | `Copy`, `Debug`, `Eq`; `Presence(PresenceNumber)` (terrain adds `Place` in 3a.4) |
| `PresenceNumber` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; opaque, `new(u64)`; a later first notice is greater |
| `PerceivedPosition` | `Copy`, `Debug`, `PartialEq`; one form so far, `At { at: WorldPosition, precision: WorldDistance }`: where, and how far off it may be |
| `Feature` | `Clone`, `Debug`, `PartialEq`; no values yet (hardness arrives in 3b) |

#### `senses`
| Item | Shape |
|---|---|
| `Sense` | Trait. Each sense gives `kind(&self) -> SenseKind`, `observer(&self) -> EntityId` and `notice(&mut self, &World) -> Vec<Noticed>` (`observation::Noticed`); the trait gives `observe(&mut self, &World) -> Result<Vec<Observation>, WorldError>`; `Send + Sync` |
| `Sight::new(EntityId) -> Sight` | One observer's eyes; implements `Sense` |
| `observer_of(EntityId) -> ObserverId` | The observer an entity is when it perceives |

#### `game_sim` (additions)
| Item | Shape |
|---|---|
| `World::creatures(&self)` | Every creature as `(EntityId, WorldPosition)`, in id order; read-only state for senses |
| `EntityId::number(self) -> u64` | The id's number, for crates that name an entity in their own terms, such as an observer id |

### Requirements and acceptance criteria
In `crates/senses/tests/sight.rs`. A test tells creatures apart by where they stand,
never by their ids, as perception must. Test names in brackets.

#### R1: Sight reports every creature in the room, the observer included, where it stands
- A creature alone sees itself, exactly where it stands.
  [`a_creature_sees_itself_where_it_stands`]
- With three creatures, each one's sight reports all three, at their positions.
  [`a_creature_sees_every_creature_in_the_room`]
- After walking, a creature is seen where it now stands.
  [`a_creature_is_seen_where_it_has_walked_to`]

#### R2: An observation says who saw, by which sense, when, and how precisely
- Its observer is the looker, its sense is sight, and it was made at the world's current
  tick, also after steps. [`an_observation_says_who_saw_it_by_which_sense_and_when`]
- Sight is exact for now, and reports no features: precision zero, features empty.
  [`sight_is_exact_and_reports_no_features`]

#### R3: A creature keeps one presence number for each observer while it exists
- The same creature has the same number at every look, while it walks.
  [`a_creature_keeps_its_number_from_look_to_look`]
- Different creatures have different numbers. [`each_creature_has_its_own_presence_number`]
- A creature first seen later has a greater number.
  [`a_creature_first_seen_later_has_a_greater_number`]
- Observations come in number order. [`observations_come_in_number_order`]

#### R4: Sight is deterministic
- Two worlds built and stepped the same way give identical observations.
  [`the_same_world_gives_the_same_observations`]

#### R5: Only a creature can see
- Sight for an id that isn't a creature in this world fails with `UnknownEntity`.
  [`an_unknown_creature_cannot_see`]

#### R6: The world reports its creatures (`crates/game-sim/tests/world.rs`)
- `World::creatures` lists every creature with where it stands, in id order.
  [`the_world_reports_every_creature_where_it_stands_in_id_order`]
- An empty world lists none. [`an_empty_world_reports_no_creatures`]
- Each creature's id has its own number. [`each_creature_has_its_own_number`]

### Done when
The tests of `observation`, `senses` and `game-sim` pass, clippy is clean, sight's
whole-room rule is marked `THROWAWAY until 4`, and the game plays as before.

## 3a.3 The session drives the character
The spike stops reading the world. It sends the player's commands and the real time that
has passed to an `api::Session`, and draws the character from the updates it gets back:
keys → command → `host` → world → sight → perception → update → marker. The walk looks the
same, now smoothed between ticks.

### Settled at its start (owner, 2026-12-23)
1. **Who writes what:** as in 3a.1. The agent writes the acceptance tests, the empty
   `view`, `perception`, `api` and `host` crates with their tooling, and the crate-boundary
   check; the owner writes the code, the spike's changes included.
2. **Commands are `Move(Direction)` and `Stop`, and so are intents** (Decision 0095-1).
   `Move` says which way, not how; the body decides whether that is walking (spec 0004).
   `Intent::Stand` becomes `Intent::Stop`, so that "stand" is free for the posture (#74).
   A posture will be a separate, lasting choice beside the movement intent, so a creature
   can crouch and move at once.
3. **Real time becomes ticks by accumulating it.** `advance(elapsed)` adds real time
   (`std::time::Duration`, never `SimDuration`) to what is left over, steps one tick per
   1/30 s, and keeps the remainder. One call adds at most `host::MAX_ADVANCE` (0.25 s); the
   excess is dropped, so after a freeze the world resumes rather than lurching, and a
   machine too slow to keep up runs in slow motion. Not calling `advance` is a pause.
4. **Perception believes the latest observation of each presence.** It gives each thing it
   believes in its own `BeliefId`, and keeps a map from sense and presence number to it, so
   binding senses later (a sound to a seen figure) changes nothing outside perception. A
   newer observation (by `when`) replaces an older one. Nothing is forgotten in 3a.
5. **The character's view is shared data, in a `view` crate** (Decision 0095-2):
   `Belief { id, at, precision }`. Perception produces it and `api`'s updates carry it;
   `view` depends only on `quantities`, so neither side depends on the other.
6. **Updates tell the frontend what to do, and frontends hold no game state** (Decision
   0095-3). `updates()` returns `Update::Add`, `Change` or `Remove`. `host` remembers which
   beliefs it has sent, and blends each belief's position between its last two ticks by how
   far real time has run towards the next, so every frontend draws smooth motion as given.
   A frontend keeps only its own map from `BeliefId` to what it drew. The blend is
   presentation only and never feeds back.
7. **`Session: Send + Sync`,** held by the client as a Bevy resource,
   `#[derive(Resource)] struct Game(Box<dyn Session>)`. It doesn't limit threading:
   systems that don't touch the session run in parallel as before, work inside a tick may
   be split across threads if it is combined in a fixed order, and `host` may later step
   the world on its own thread behind the same API.
8. **The spike builds the session until 3a.5,** marked throwaway: the room as now, a
   `World`, the character (as `player.rs` now), then `PlaySession`. Its floor tiles still
   come from spec 0003's adapter until 3a.4.
9. **The crate boundaries are an allow-list checked in CI** (`ci/crate_boundaries.py`):
   each workspace crate lists the workspace crates it may depend on, and any other `path`
   dependency, or an unlisted crate, fails.

   | Crate | May depend on |
   |---|---|
   | `quantities` | — |
   | `observation`, `view` | `quantities` |
   | `game-sim` | `quantities` |
   | `senses` | `quantities`, `observation`, `game-sim` |
   | `perception` | `quantities`, `observation`, `view` |
   | `api` | `quantities`, `view` |
   | `host` | every headless crate above |
   | `bevy-spike` | `quantities`, `game-sim`, `view`, `api`, `host` (until 3a.5: then `bevy-client` may use only `quantities`, `view` and `api`) |
10. **More, settled during the step (owner, 2026-12-24):**
    - **Blending is a spatial operation:** `WorldPosition::toward(other, Progress)` in
      `quantities`, where `Progress` is how far along, from 0 to 1 (units are types; the
      owner's name). It can't fail: a point between two positions in the world is in the
      world. `host`'s clock gives its progress towards the next tick as a `Progress`.
    - **A belief's location is an enum,** `BeliefLocation` (owner's name), with one form now, `At { at,
      precision }`. Like `PerceivedPosition`, it gains `Toward` (a bearing), `Within` (an
      area inferred over time, such as a smell narrowed down) and `Unplaced` with the senses
      that need them (#92). What the character makes of a belief ("a bad smell", "like a
      rat") is interpretation, which beliefs may carry and observations never do; it comes
      with 3b's knowledge.
    - **Perception keys presences by a named `SensedPresence { sense, number }`,** private to
      it: an index into the beliefs, many presences to one belief once senses bind.
    - **Perception's own record of each belief is a `BeliefRecord`** (owner's name), private to
      it: where the thing is believed to be and when that was last observed, and later its
      candidate kinds, impressions and sources. It makes the outward `view::Belief` on
      request, so nothing of perception's working state reaches a frontend.
    - **The crate is `host`** (owner, 2026-12-25; Decision 0095-4): it hosts the player's
      session on the referee's side of the boundary, where "play" read as a player layer.
    - **Names that read as one sequence** (owner, 2026-12-25): each tick, every sense
      *observes* the world (`Sense::observe`, renamed from `perceive`), perception
      *believes* what is observed (`Perception::believe`, renamed from `observe`), and
      `host` *records* where each belief is (`Interpolator::record`). For the frontend,
      `Interpolator::between(progress)` places each belief between its last two ticked
      locations (a `KeyframePair`, owner's names), and `Shown::instruct` turns them into
      `Add`, `Change` or `Remove`, by what the frontend has been shown.
      `Actor::sense` is one tick's sensing.
    - **The character is an `Actor`** (owner, 2026-12-27; Decision 0095-5): a creature's
      senses, perception and intent, the same for any creature that senses and acts.
      `PlaySession` holds the player's as `character`, turns `Command`s into `Intent`s for
      it, and runs time and the frontend's side. Where intents come from is a driver (#76),
      which waits for the first NPC.
    - **An actor holds its senses as a list,** `Vec<Box<dyn Sense>>`, run in
      a fixed order each tick, so `host` isn't written for sight alone. In 3a the list is
      sight; later it comes from the creature's body and abilities (Decision 0018-2, #57).
      `Sense` is `Send + Sync`, so the session stays thread-safe.
    - **`Stop` is what the mind wants, not what the body can do.** The body comes to rest as
      its abilities allow: at once for a walker now, slowing with momentum (#50), gliding,
      circling or landing for a flier that can't hover (#57).

### Public API the tests assume

#### `view`
| Item | Shape |
|---|---|
| `BeliefId` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; `new(u64)`; stable while its belief is held |
| `Belief` | `Copy`, `Debug`, `PartialEq`; public fields `id: BeliefId`, `location: BeliefLocation` |
| `BeliefLocation` | `Copy`, `Debug`, `PartialEq`; one form so far, `At { at: WorldPosition, precision: WorldDistance }` |

#### `quantities` (additions)
| Item | Shape |
|---|---|
| `progress::Progress` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`; how far along, from 0 to 1 inclusive. `new(f64) -> Result<Progress, ProgressError>`, `value(self) -> f64`, `NONE`, `COMPLETE` |
| `progress::ProgressError` | `Debug`, `PartialEq`; `NotFinite`, `OutOfRange` |
| `WorldPosition::toward(self, other: WorldPosition, by: Progress) -> WorldPosition` | `by` of the way from `self` to `other`: itself at `NONE`, `other` at `COMPLETE` |

#### `perception`
| Item | Shape |
|---|---|
| `Perception::new() -> Perception` | One character's beliefs, none yet |
| `Perception::believe(&mut self, &Observation)` | The one way in (Decision 0021-1) |
| `Perception::beliefs(&self)` | Every belief, as `Belief`, in `BeliefId` order |

`observation::SenseKind` gains `PartialOrd` and `Ord`, so perception can key a map by it.

#### `api`
| Item | Shape |
|---|---|
| `Session` | Trait, `Send + Sync`: `command(&mut self, Command)`, `advance(&mut self, Duration)`, `updates(&mut self) -> Vec<Update>` |
| `Command` | `Copy`, `Debug`, `PartialEq`; `Move(Direction)`, `Stop` |
| `Update` | `Clone`, `Debug`, `PartialEq`; `Add(Belief)`, `Change(Belief)`, `Remove(BeliefId)` |

#### `host`
| Item | Shape |
|---|---|
| `PlaySession::new(World, EntityId) -> Result<PlaySession, WorldError>` | The player's session, driving that creature; `UnknownEntity` if it isn't one. It perceives once at the start, so the first updates show the world before any tick |
| `PlaySession` implements `Session` | Each tick: the latest command's intent, `World::step`, sight, perception |
| `MAX_ADVANCE: Duration` | 250 ms: the most one `advance` adds |

#### `game_sim` (rename)
`Intent::Stand` becomes `Intent::Stop`.

### Requirements and acceptance criteria
Test names in brackets. In `host/tests/session.rs` the character stands on a flat floor
and walks at 1.5 m/s (0.05 m a tick); positions are read from the updates, never from the
world, and compared within 1e-9 m.

#### R1: Real time becomes whole ticks (`host/tests/session.rs`)
- Each second of play moves a moving character 1.5 m: 30 ticks.
  [`each_second_of_play_is_thirty_ticks`]
- Time is carried between calls: four calls of 10 ms show the same as one of 40 ms.
  [`time_left_over_is_carried_to_the_next_call`]
- A frame of 1/30 s, which a `Duration` rounds to 33 333 333 ns, is one tick: thirty such
  frames show the same as one second (owner, 2026-12-27).
  [`a_frame_of_a_thirtieth_of_a_second_is_one_tick`]
- Without `advance`, nothing moves. [`nothing_moves_without_advancing`]
- One long call shows the same as one of `MAX_ADVANCE`.
  [`a_long_stall_advances_no_more_than_the_cap`]

#### R2: Commands steer the character (`host/tests/session.rs`)
- `Move` east moves it east and not north. [`move_moves_the_character_that_way`]
- `Stop` stops it: once it has stopped, more time moves it no further.
  [`stop_stops_the_character`]

#### R3: Updates tell the frontend what to do (`host/tests/session.rs`)
- The first updates add the character where it stands, exactly.
  [`the_first_updates_add_the_character_where_it_stands`]
- Later updates change that same belief and never add it again.
  [`later_updates_change_the_same_belief`]
- Every creature in the room is reported, each as its own belief.
  [`every_creature_in_the_room_is_reported`]

#### R4: Positions are blended between ticks (`host/tests/session.rs`)
- Half a tick after a whole number of ticks, a moving character is shown half a tick's
  travel (0.025 m) further on. [`positions_are_blended_between_ticks`]

#### R5: A session is deterministic, thread-safe, and only for a creature
- Two sessions given the same commands and the same real time give the same updates.
  [`the_same_play_gives_the_same_updates`]
- `PlaySession` can be held as `Box<dyn Session>`, so it is `Send + Sync` (compile-time).
  [`a_play_session_is_a_thread_safe_session`]
- A session for an id that isn't a creature fails with `UnknownEntity`.
  [`a_session_needs_a_creature_to_drive`]

#### R6: Perception believes what it sees (`perception/tests/beliefs.rs`)
- An observation of a new presence forms a belief where it was seen.
  [`a_new_presence_forms_a_belief_where_it_was_seen`]
- A later observation of the same presence moves that belief, and adds none.
  [`a_later_observation_moves_the_same_belief`]
- An older observation doesn't replace a newer one.
  [`an_older_observation_does_not_replace_a_newer_one`]
- Two presences are two beliefs, listed in the order they were formed.
  [`each_presence_is_its_own_belief_in_the_order_formed`]

The same presence number from two different senses being two beliefs is tested when there
is a second sense.

#### R7: The crate boundaries hold (`ci/test_crate_boundaries.py`)
- An allowed dependency passes; a dependency not on the list fails, naming both crates; an
  unlisted crate fails. This repository's manifests obey the list.

#### R8: Progress from one position toward another (`quantities/tests/progress.rs`, `spatial.rs`)
- Progress is from 0 to 1 inclusive; outside that, or not finite, it is refused.
  [`progress_is_from_zero_to_one`, `progress_outside_zero_to_one_is_refused`]
- `toward` gives the start at `NONE`, the end at `COMPLETE`, and the point that far along,
  in negative space too. [`toward_goes_that_far_along_the_way`,
  `toward_at_zero_and_one_gives_the_ends`]

### Done when
The tests of every headless crate and the tooling pass, clippy is clean, the spike walks the
character as before through the session (smoothly), and the throwaway markers above are in
place.

## 3a.4 Terrain from updates
The spike stops reading terrain truth. Sight samples the terrain in regions. Perception believes each region as a place, and the session sends it as an update. The client finds each region's tops with `form` and draws the same 1 m tiles as before:
fills → terrain → sight → perception → update → tops → tiles. Spec 0003's adapter goes.

### Settled at its start (owner, 2026-12-27)
1. **Who writes what:** as in 3a.3. The agent writes the acceptance tests, the empty
   `form` crate and its tooling; the owner writes the code, the spike's changes included.
2. **A region is a cube of 16 samples a side, fixed in world space** (Decision 0108-1):
   4 m at sight's 0.25 m spacing, named by its (x, y, z) index. Cubes are #78's chunk
   shape, so the region doesn't change at Step E. A region is a filing box, never drawn:
   it says which samples travel together. *Risks:* a top on a shared boundary drawn twice
   or not at all (tested); regions of only air or rock sent for nothing.
3. **A region's volume is a signed distance and, where solid, a stand-in look per sample**
   (Decision 0108-1): its 16³ samples and a one-sample apron copied from its neighbours,
   18³ in all, the apron's width one named constant. A region draws only the cells that
   start at its own samples, so it can be drawn alone and no seam is drawn twice
   (`fast-surface-nets` does the same). Any surface-finding method reads it: tops now, a
   heightfield in 3a.6, full meshing in #58.
4. **Evidence and beliefs come in kinds: presences and places** (Decision 0108-2).
   `Noticed` is an enum, `Presence { number, position, features }` or `Place(PlaceForm)`,
   and so is what a belief holds: `BeliefContent::Presence { location }` or
   `BeliefContent::Place(PlaceForm)`. A region is `PlaceForm::Region`. Occurrences arrive with
   the first sense that reports one; a touched surface would be another place form (3b.2).
   One `BeliefId` sequence covers every belief, and perception keeps privately which
   region or presence each belief is of. *Risks:* every consumer matches every kind; region
   and touched surface may turn out not to be forms of one thing (3b.3).
5. **The session sends only what changed** (Decision 0108-2). `Shown` sends `Change` only
   for a belief that differs from what was last sent, comparing volumes by `Arc::ptr_eq`,
   so an unchanged region is sent once. `Interpolator` blends presences and passes places
   through. `Shown`'s marker becomes `THROWAWAY until Step E: send only the regions that
   changed, per chunk (#78)`.
6. **The shared types live in a new headless crate, `form`** (Decision 0108-3):
   `RegionIndex`, `SampledVolume`, the stand-in `Look` and `PlaceForm`. `observation` and
   `view` both depend on it, so one volume passes from evidence to belief to update behind
   one `Arc`, never copied. Only shapes and what is seen of them belong in it.
7. **Top-finding is `SampledVolume::tops()`, in `form`:** each top as a `WorldPosition`
   (z between samples) and its look. The client decides how to draw tops. *Risk:* the
   strict lints fight geometry code; #58's full mesher may live in the client.
8. **Terrain is seen at the first look, and again only when its revision moves**
   (Decision 0108-4). `game-sim` counts changes to its terrain; each `Sight` remembers the
   revision it last reported. Step E adds change bounds as world occurrences (#106), so
   only changed regions are resampled. The revision stays, to catch an event a sense
   missed.
   Sight covers the terrain's extent **grown by one sample on its low side**: a face on the
   extent's low edge lies in the cell that starts at the air sample below it, which the
   region below owns, so that region is sent too (owner, 2026-12-27, from the 3D mock-up).
   The room is then 4 × 4 × 2 = 32 regions. *Risk:* regions of almost only air are sent.
9. **Sight reads terrain in bulk** (Decision 0108-4): `Terrain::read_block` fills a buffer
   the caller reuses with the terrain's own samples, in order, so reading a region costs
   18 × 18 range scans of 18 samples, with no lookups per sample. Sight samples at 0.25 m,
   the terrain's own spacing in 3a; terrain stored at another spacing isn't seen until
   acuity brings resampling (slice 4).
10. **Each tick's sensing is bounded by reach and change, never by the size of the world**
    (Decision 0108-4). Spreading big changes across ticks, and keeping frames off the
    senses' thread, are #107.
11. **`World::fill(bounds, material)`** changes the world's terrain, and raises its
    revision, marked `THROWAWAY until Step E: digging and deposition through the world's
    rules`. It doesn't move creatures. It exists so that seeing changed terrain is tested
    now.
12. **Colours before appearance:** sight maps material to a stand-in `Look` (soil looks
    `Earthy`, rock `Stony`), marked `THROWAWAY until 3b.1`. Material never leaves sight. The
    client maps a look to a colour and shades it by height, as spec 0003 did. *Risk:* code
    that isn't drawing reads the look as if it were material; 3b.1 tests that two
    materials share one look.
13. **The same 1 m tiles:** the client draws a tile for each top at a tile's centre
    (x and y at 0.5 m, 1.5 m, …), higher tops over lower, marked `THROWAWAY until 3a.6`. The
    showcase stills should match the previous ones, within shading rounding.
14. **More, captured for later:** thin and destructible elements finer than the spacing,
    and objects as presences with their own volumes (#105); where engravings, claw marks
    and chips fall (#62); storage at the scale of the full game (#78).

### Public API the tests assume

#### `quantities` (additions)
| Item | Shape |
|---|---|
| `spatial::SurfaceDistance` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`; how far a point is from the nearest surface, negative inside solid. `from_metres(f64) -> Result<SurfaceDistance, DistanceError>` (only `NotFinite`), `metres(self) -> f64`, `is_solid(self) -> bool` (zero or below, Decision 0005) |
| `WorldCoordinate::lower_by(self, WorldDistance) -> Result<WorldCoordinate, CoordinateError>` | That much lower; `OutOfRange` past the world limit. Sight's first use: growing the extent by one sample on its low side (3a.1 said it would arrive with the first lowering) |
| `SurfaceDistance::outside(WorldDistance) -> SurfaceDistance` | That far into open air; can't fail, as a `WorldDistance` is finite |
| `SurfaceDistance::min(self, SurfaceDistance) -> SurfaceDistance` | The smaller: the union of two solids |
| `SurfaceDistance::toward(self, SurfaceDistance, Progress) -> SurfaceDistance` | That far from `self` to the other; finite for any two surface distances |
| `WorldBounds::has_volume(self) -> bool` | Thicker than zero on every axis; flat bounds stay valid, for reading a column or a point |
| `WorldBounds::enclosing(self, WorldBounds) -> WorldBounds` | The smallest bounds holding both; can't fail |
| `WorldBounds::signed_distance_to(self, WorldPosition) -> SurfaceDistance` | The box's distance: negative inside, to the nearest face; positive outside, to the nearest face, edge or corner. Moved from `game-sim`'s `box_distance`; can't fail, as positions are within the world limit |

#### `game_sim` (additions)
| Item | Shape |
|---|---|
| `World::terrain(&self) -> &Terrain` | The world's terrain, read-only, for senses |
| `World::fill(&mut self, WorldBounds, Material) -> Result<(), TerrainError>` | `THROWAWAY until Step E`. Fills the world's terrain; creatures aren't moved; `NoVolume` as `Terrain::fill` |
| `Terrain::fill(&mut self, WorldBounds, Material) -> Result<(), TerrainError>` | Now returns a `Result`: `TerrainError::NoVolume` for a region of zero thickness, which changes nothing (owner, 2026-12-27; spec 0002 R2 follows) |
| `Terrain::spacing(&self) -> WorldDistance` | How far apart its samples are |
| `Terrain::extent(&self) -> Option<WorldBounds>` | The smallest bounds holding everything filled; `None` if nothing is |
| `Terrain::revision(&self) -> TerrainRevision` | Raised by each `fill`; reading never changes it |
| `TerrainRevision` | `Copy`, `Debug`, `Eq`, `Ord`; opaque; a later revision is greater |
| `Terrain::read_block(&self, WorldBounds, &mut Vec<TerrainSample>) -> Result<(), TerrainError>` | Replaces the buffer's contents with the terrain's samples at every sample point in the bounds, edges included, z fastest, then y, then x. Linear in the samples read. `TerrainError::OffGrid` if a corner of the bounds isn't a sample point |
| `TerrainSample` | `Copy`, `Debug`, `PartialEq`; public fields `distance: SurfaceDistance` (in open air, at most one spacing: farther is stored as one spacing) and `material: Option<Material>` (`None` in open air) |
| `TerrainError::OffGrid`, `TerrainError::NoVolume` | New variants |

#### `form` (new)
| Item | Shape |
|---|---|
| `SAMPLES_PER_SIDE: usize` | 16: the samples a region owns along each axis |
| `APRON: usize` | 1: the samples copied from each neighbour on each side |
| `sample_spacing() -> WorldDistance` | 0.25 m: sight's spacing, so a region is 4 m a side |
| `RegionIndex` | `Copy`, `Debug`, `Eq`, `Ord`, `Hash`; public fields `x`, `y`, `z: i64` |
| `RegionIndex::containing(WorldPosition) -> RegionIndex` | The region whose owned cube holds the position: region 0 owns [0, 4) m on each axis |
| `RegionIndex::covering(WorldBounds) -> Vec<RegionIndex>` | Every region from the one containing the bounds' minimum to the one containing their maximum, in index order, so a face on the far edge isn't dropped |
| `RegionIndex::sampled_bounds(self) -> Result<WorldBounds, CoordinateError>` | Its sample points, the apron included: region 0 runs from -0.25 m to 4 m on each axis |
| `Look` | `Copy`, `Debug`, `Eq`; `Earthy`, `Stony`. `THROWAWAY until 3b.1` |
| `VolumeSample` | `Copy`, `Debug`, `PartialEq`; public fields `distance: SurfaceDistance`, `look: Option<Look>` |
| `SampledVolume::new(RegionIndex, Vec<VolumeSample>) -> Result<SampledVolume, VolumeError>` | A region's samples, in `read_block`'s order over its sampled bounds; `VolumeError::WrongCount` unless there are 18³ |
| `SampledVolume::region(&self) -> RegionIndex` | Which region it is |
| `SampledVolume::sample_at(&self, WorldPosition) -> Option<VolumeSample>` | The sample at a sample point within its sampled bounds; `None` elsewhere |
| `SampledVolume::tops(&self) -> Vec<Top>` | Every place in the cells that start at its own samples where solid gives way to air going up, in order of x, then y, then z. Linear in its samples, and allocates the list |
| `Top` | `Copy`, `Debug`, `PartialEq`; public fields `at: WorldPosition` (on a sample column; z interpolated between samples) and `look: Look` (the solid sample beneath) |
| `PlaceForm` | `Clone`, `Debug`, `PartialEq`; one form so far, `Region(Arc<SampledVolume>)` |
| `VolumeError` | `Debug`, `PartialEq`; `WrongCount` |

#### `observation` (changes)
`Noticed` becomes an enum: `Presence { number: PresenceNumber, position: PerceivedPosition,
features: Vec<Feature> }` and `Place(PlaceForm)`. `Subject` goes, folded into the kinds.

#### `senses` (changes)
`Sight` also reports the terrain: at its first look, every region covering the terrain's
extent grown by one sample (0.25 m) on its low side, as `Noticed::Place(PlaceForm::Region(..))`. After that, only when the terrain's
revision has moved: all of them again, until #106. Presences come first in number order,
then places in region order.

#### `view` (changes)
| Item | Shape |
|---|---|
| `Belief` | `Clone`, `Debug`, `PartialEq` (no longer `Copy`); public fields `id: BeliefId`, `content: BeliefContent` |
| `BeliefContent` | `Clone`, `Debug`, `PartialEq`; `Presence { location: BeliefLocation }`, `Place(PlaceForm)` |

#### `api`, `host`, `perception`
No new items. `Update` carries the new `Belief`. `Perception::believe` takes place
observations too, and `beliefs()` lists every belief, of either kind, in `BeliefId` order.

### Requirements and acceptance criteria
Test names in brackets.

#### R1: The terrain reports itself to senses (`game-sim/tests/terrain.rs`, `world.rs`)
- A block read gives every sample point in its bounds, edges included, and replaces what
  the buffer held. [`a_block_read_gives_every_sample_in_its_bounds`,
  `a_block_read_replaces_what_the_buffer_held`]
- Samples come z fastest, then y, then x. [`a_block_read_lists_z_fastest_then_y_then_x`]
- Each sample is a signed distance and the material where solid: a floor's top at 0 m
  reads -0.25 m and soil a sample below, 0 m and soil on it, 0.25 m and nothing above, and
  at most one spacing farther up. [`a_block_read_gives_signed_distances_and_materials`]
- Bounds whose corners aren't sample points are refused with `OffGrid`.
  [`a_block_off_the_sample_points_is_refused`]
- Each fill raises the revision; reading doesn't. [`each_fill_raises_the_revision`,
  `reading_leaves_the_revision_alone`]
- The extent holds every fill; empty terrain has none. [`the_extent_holds_every_fill`,
  `empty_terrain_has_no_extent`]
- Terrain reports its spacing. [`terrain_reports_its_spacing`]
- A fill of zero thickness is refused with `NoVolume`, and changes neither the terrain, its
  extent nor its revision. [`a_fill_of_zero_thickness_is_refused`]
- The world reports its terrain, and a fill through the world changes it and raises its
  revision. [`the_world_reports_its_terrain`, `filling_the_world_changes_its_terrain`]

#### R2: A signed distance to a surface (`quantities/tests/spatial.rs`)
- It keeps its sign, refuses what isn't finite, and is solid at zero or below.
  [`a_surface_distance_keeps_its_sign`, `a_surface_distance_must_be_finite`,
  `a_surface_distance_is_solid_at_zero_and_below`]
- A coordinate is lowered by a distance, in negative space too; by zero it stays; onto the
  world limit is allowed and past it fails with `OutOfRange`.
  [`lowering_a_coordinate_subtracts_the_distance`, `lowering_by_zero_changes_nothing`,
  `lowering_onto_the_world_limit_is_allowed`, `lowering_past_the_world_limit_fails`]
- The terrain computes surface distances without ever handling a `Result` (owner,
  2026-12-27): air a length away, the smaller of two, a blend between two that stays finite
  even between the largest, and a box's signed distance, finite between world extremes.
  [`outside_a_length_is_that_far_into_the_air`, `the_smaller_of_two_surface_distances_is_kept`,
  `toward_blends_two_surface_distances`, `toward_stays_finite_between_the_largest_distances`,
  `a_box_is_a_signed_distance_from_its_surface`, `a_box_distance_between_world_extremes_is_finite`]
- Bounds have volume only when thicker than zero on every axis, and the bounds enclosing
  two take the lowest and highest corners.
  [`bounds_have_volume_only_when_thicker_than_zero_on_every_axis`,
  `bounds_enclosing_both_take_the_lowest_and_highest_corners`]

#### R3: Regions are fixed cubes of space (`form/tests/region.rs`)
- A region is 16 samples of 0.25 m a side, with a one-sample apron.
  [`a_region_is_sixteen_samples_of_a_quarter_metre_with_a_one_sample_apron`]
- Region 0 owns [0, 4) m on each axis; 4 m starts region 1; just below 0 is region -1.
  [`a_region_owns_four_metres_a_side`]
- Its sampled bounds add one sample on each side: -0.25 m to 4 m.
  [`a_region_is_sampled_with_a_one_sample_apron`]
- `covering` lists every region the bounds meet, their far edges included, in index
  order: spec 0003's room (0 to 10 m, 0 to 8 m, -0.5 to 2 m) is 3 × 3 × 2 of them; bounds
  inside one region are covered by it alone. [`covering_lists_every_region_the_bounds_meet`,
  `bounds_within_one_region_are_covered_by_it_alone`]

#### R4: A volume and its tops (`form/tests/volume.rs`)
- A volume needs exactly its 18³ samples. [`a_volume_needs_exactly_its_samples`]
- It gives the sample at each of its sample points, and none elsewhere.
  [`a_volume_gives_the_sample_at_a_point`]
- A flat floor whose top lies between samples has one top per column, at its height, not
  snapped to a sample. [`a_floor_between_samples_has_one_top_per_column`]
- A column through a cave has two tops. [`a_column_through_a_cave_has_two_tops`]
- A top carries the look beneath it. [`a_top_carries_the_look_beneath_it`]
- A top on a region's boundary is found once, by the region above, never by the one
  below. [`a_top_on_a_region_boundary_is_found_once`]
- A region of only air, or only solid, has no tops. [`a_region_without_a_surface_has_no_tops`]

#### R5: Sight sees the terrain (`senses/tests/sight_of_terrain.rs`)
- The first look sees every region covering the terrain's extent grown by one sample on
  its low side, once, after the presences: a face on the extent's low edge is seen, in the
  region below. [`the_first_look_sees_every_region_of_the_terrain`,
  `a_face_on_the_terrains_low_edge_is_seen`]
- A region is seen as its samples: the terrain's distances, with soil looking `Earthy`,
  rock `Stony`, and air no look. [`a_region_is_seen_as_the_terrain_there`,
  `soil_and_rock_look_different_and_air_has_no_look`]
- Unchanged terrain isn't seen again; after a fill it is, as it is now, and then not again.
  A new sight takes a full first look. [`unchanged_terrain_is_not_seen_again`,
  `terrain_is_seen_again_after_it_changes`, `a_new_sight_takes_a_full_first_look`]
- Terrain stored at another spacing isn't seen (until acuity, slice 4).
  [`terrain_at_another_spacing_is_not_seen`]

The 3a.2 tests in `sight.rs` read presences through `Noticed::Presence`, and
`observation/tests/observation.rs` builds both kinds from public parts
[`a_place_is_noticed_by_its_form`].

#### R6: Perception believes places (`perception/tests/beliefs.rs`)
- A region observation forms a belief of that place.
  [`a_new_region_forms_a_belief_of_that_place`]
- A later observation of the same region replaces its volume in the same belief; an older
  one doesn't. [`a_later_observation_of_a_region_replaces_its_volume`,
  `an_older_region_observation_does_not_replace_a_newer_one`]
- Presences and places share one id sequence, in the order formed.
  [`presences_and_places_share_one_id_sequence`]

#### R7: The session sends terrain once, and what changes (`host/tests/terrain.rs`)
In a room of soil and rock at 0.25 m. 3a.3's tests in `session.rs` follow the character's
own belief.
- The first updates add every region of the room, its low side grown by one sample (32),
  after the character.
  [`the_first_updates_add_every_region_of_the_room`]
- An unchanged region is never sent again, while a walking character changes every call.
  [`an_unchanged_region_is_never_sent_again`]
- A character standing still isn't sent again either. [`nothing_unchanged_is_sent_again`]
- The tops of the regions sent are the room's: a tile's centre in the corridor at 0 m, on
  the low step at 0.5 m, on a wall at 2 m. [`the_regions_sent_have_the_rooms_tops`]

#### R8: The crate boundaries hold (`ci/test_crate_boundaries.py`)
`form` may depend on `quantities` only; `observation`, `view`, `senses`, `perception` and
the spike may also depend on `form`.

### Done when
The tests of every headless crate and the tooling pass, clippy is clean, `terrain_view/`
is gone, the spike draws the room's tiles from updates as before (the showcase stills
match), and the throwaway markers above are in place.

## 3a.5 Client and game
The spike splits into three packages:
- a client that only draws what an `api::Session` sends;
- a headless library that builds the session;
- a thin binary that joins them.

The game plays exactly as before, run with `cargo run -p sundered-sight`. `engines/bevy-spike` goes, and the release, build-key, packaging, CI and showcase tooling follow the new binary.

### Settled at its start (owner, 2026-12-28)
1. **Who writes what:** as in 3a.4. The agent writes this section, the Decisions, the red
   tests, and every tooling move. The owner writes the code. Each step is pushed on its own,
   so the owner can review it before the next.
2. **Each folder has one role** (Decision 0112-1). `crates/` holds the headless crates,
   `frontends/` the clients, and `apps/` the binaries and the libraries that compose a game.
   - `frontends/bevy-client` is the Bevy client.
   - `apps/game` is the headless library that builds the session.
   - `apps/sundered-sight` is the binary.

   `engines/` keeps the Fyrox spike. *Risk:* `apps/` is a folder of few. World-authoring
   tools would join it (#111).
3. **A frontend is a trait in `api`** (Decision 0112-2):
   `Frontend::run(self: Box<Self>, Box<dyn Session>) -> Result<(), FrontendError>`.
   `game::play(Box<dyn Frontend>) -> Result<(), GameError>` builds the session and hands it
   over. `game` never names a frontend: only the binary's `main` does, and it maps the result
   to an exit code. `FrontendError` wraps the frontend's own error, opaque to `api` but with
   its chain of causes kept (owner, 2026-12-28), since `api` can't know any frontend's
   failures. *Risks:* the trait's shape may not suit a second
   frontend (it's one method, so changing it is cheap); Bevy still panics on some startup
   failures, which never reach the `Result`.
4. **The client may depend only on `api`, `view`, `form` and `quantities`,** with Bevy
   (Decision 0112-2). It never sees the world: the crate-boundary check enforces it. The
   capture flags are the client's, parsed by `BevyClient::from_args`.
5. **`game` is a headless library, and the binary is separate** (Decision 0112-2), so the
   crate-boundary check enforces that `game` never depends on a frontend. `game` keeps the
   headless rules (Decision 0080): no panics, size limits, mutation testing, cloud builds. It
   is tested with a fake frontend that records what it's given.
6. **The room, the character's physique and its spawn point stay code, in `game`,** marked
   `THROWAWAY until 3b.1: content as data (#109)`. 3b.1's materials as data settle the
   format once, for materials, rooms and creatures (#109). *Risk:* more content gets written
   in code before then (warning sign: a second room in code).
7. **The walk is checked both ways** (owner, 2026-12-28): as the player sees it, and as it
   really is, so no package outside `game` reaches the world.
   - *Seen,* in `apps/sundered-sight/tests/walk.rs`: the room scenario's keys go through
     the client's capture plan and keys into `game::session()`, and the character's
     presence belief is followed leg by leg. The session shows each tick a frame later,
     blended, so spec 0004's criteria are checked against what is shown.
   - *Truth,* in `apps/game/tests/walk.rs`: `game` walks its world with commands the test
     writes, and checks the room's rules (walls, steps, the soil bed) against the world.

   *Risks:* the scenario and `game`'s walk drift apart (warning sign: a scenario edit with
   neither walk test changed); sight gaining noise or delay breaks the seen check for
   reasons that aren't the walk (warning sign: `walk.rs` edited in a perception PR).
8. **The frontend is chosen at launch,** with `--frontend <name>`, `bevy` by default
   (owner, 2026-12-28). The binary takes the flag out and hands the rest of the arguments
   to the frontend it names; an unknown name fails, listing the names it knows. Every
   frontend is compiled in for now. When a second arrives, each goes behind its own
   default-on Cargo feature and the flag picks among those built. Switching frontend
   while playing is captured as #114. *Risks:* the binary's flag parsing grows into a
   second argument parser (warning sign: it reads any flag but `--frontend`); every
   frontend compiled in slows the build (warning sign: a second frontend with no feature).
   The names are kept by hand (`FrontendName::ALL` and `name`) while there is one; with a
   second frontend, strum's derives list and name each from its variant (owner,
   2026-12-28, from this step's review).

### Public API the tests assume

#### `api` (additions)
| Item | Shape |
|---|---|
| `Frontend` | Trait: `run(self: Box<Self>, session: Box<dyn Session>) -> Result<(), FrontendError>`: runs the game until the player quits |
| `FrontendError` | `Debug`, `Display`, `std::error::Error`, `Send + Sync`; `new(source: impl Into<Box<dyn Error + Send + Sync>>) -> FrontendError` wraps the frontend's own error (or a message: `&str` and `String` convert); `source()` returns it |

#### `game` (new, `apps/game`)
| Item | Shape |
|---|---|
| `play(Box<dyn Frontend>) -> Result<(), GameError>` | Builds the room, the character and the session, then runs the frontend on it |
| `session() -> Result<Box<dyn Session>, GameError>` | The session `play` hands a frontend: the room, with the character at its spawn point; its errors are `play`'s first two |
| `dungeon_room() -> Terrain`, `spawn_point() -> WorldPosition`, `physique() -> Physique` | The room, where the character starts, and its body: the content `game` builds its world from, public so its walk test builds the same world. `THROWAWAY until 3b.1` with the rest of the content (#109) |
| `GameError` | `Debug`, `Display`, `std::error::Error` (its `source()` is the wrapped error); `Spawn(SpawnError)` if the character can't be placed, `Session(WorldError)` if its session can't be made, `Frontend(FrontendError)` if the frontend stopped on a failure |

#### `bevy_client` (new, `frontends/bevy-client`; moved from the spike)
| Item | Shape |
|---|---|
| `BevyClient::from_args(impl IntoIterator<Item = String>) -> BevyClient` | The client, with its capture flags read from the arguments after the program name and `--frontend` |
| `BevyClient` implements `Frontend` | Runs the Bevy app on the session; `AppExit::Error` becomes a `FrontendError` |
| `keys::command_from(&ButtonInput<KeyCode>) -> Command` | What the held keys tell the character |
| `capture::{CaptureArgs, Hold, CapturePlan, key_named}` | The capture plan and the key names it holds: public, so the binary's walk test replays a scenario as the client does |

#### `sundered-sight` (new, `apps/sundered-sight`)
A binary, and a small library for what its `main` reads from the command line (settled
point 8):

| Item | Shape |
|---|---|
| `FrontendName` | `Debug`, `PartialEq`; enum of the frontends the binary can run: `Bevy` (the default) |
| `Launch::from_args(impl IntoIterator<Item = String>) -> Result<Launch, LaunchError>` | Reads the arguments, program name included: `--frontend <name>` anywhere picks the frontend |
| `Launch` | Plain data, `Debug`: `frontend: FrontendName`, `args: Vec<String>` (the rest, in order, without the program name), for the frontend to read |
| `LaunchError` | `Debug`, `Display`, `std::error::Error`, `PartialEq`; why the arguments can't pick a frontend |

`main` reads a `Launch`, builds the frontend it names from its `args`, and passes it to
`game::play`. It exits with success, or prints the error and fails.

### Requirements and acceptance criteria
Test names in brackets.

#### R1: A frontend can say why it stopped (`api/tests/frontend.rs`)
- A frontend error keeps the frontend's own error as its source, and shows it.
  [`a_frontend_error_keeps_the_frontends_own_error`]
- A message alone is enough to make one. [`a_frontend_error_can_be_just_a_message`]
- Any type with a `run` of the right shape is a frontend that can be held as
  `Box<dyn Frontend>` (compile-time). [`a_frontend_can_be_held_as_a_trait_object`]

#### R2: `game` builds the session and hands it over (`apps/game/tests/play.rs`)
A fake frontend records the updates it's given, and can drive the session.
- The frontend is given a session whose first updates add the character, then every region
  of the room (32). [`the_frontend_is_given_the_room_and_the_character`]
- The character starts where the room's spawn point puts it, on the floor.
  [`the_character_starts_at_the_spawn_point`]
- The frontend drives the session: a second of walking east moves the character east.
  [`the_frontend_drives_the_session`]
- A frontend that fails makes `play` fail, with the frontend's error as its cause, and the
  game's error shows the frontend's reason. [`a_failing_frontend_fails_play`]
- A frontend that ends normally makes `play` succeed. [`a_frontend_that_ends_ends_play`]

#### R3: The client and the binary keep the spike's behaviour (`frontends/bevy-client`, `apps/sundered-sight`)
The spike's unit tests move with their code:
- to the client: tiles, screen, keys and capture;
- to `game`: the room and its tests.

The walk replay becomes two tests, R5 and R6 (settled point 7).

#### R4: The tooling follows the new layout (`ci/test_*.py`, `.claude/hooks/test_*.py`)
- `ci/changed_areas.py` has an area for each new package, and none for the spike.
- The crate boundaries allow:
  - `bevy-client`: only `api`, `view`, `form` and `quantities`;
  - `game`: only headless crates;
  - `sundered-sight`: `game`, `api` and `bevy-client`, and for its walk test what a
    frontend sees (`view`, `quantities`), never `game-sim`.
- `game` keeps the headless rules (the size check, mutation testing, pre-commit and cloud
  builds), and the session guard still blocks building the client and the binary.
- The release, build key, packaging and showcase name the `sundered-sight` binary.

#### R5: The walk is right in the world (`apps/game/tests/walk.rs`)
`game`'s world, walked by commands a tick at a time.
- Walking into a wall stops the character no further from its face than a tick's travel
  and a grid spacing, and walking on diagonally doesn't slide it along.
  [`a_wall_stops_the_character_without_sliding`]
- A diagonal moves equally on both axes, at walking speed.
  [`a_diagonal_walks_at_walking_speed`]
- Walking over the soil bed goes up 0.25 m and back down.
  [`the_character_walks_over_the_soil_bed`]
- Walking south climbs the lower and upper steps, and walking back down from the top
  comes down both. [`the_character_climbs_both_steps_and_back_down`]

#### R6: The walk is seen as the scenario plays it (`apps/sundered-sight/tests/walk.rs`)
The room scenario's keys drive `game::session()` through the client's capture plan and
keys, one tick a frame as a capture runs. Each leg is followed by the character's
presence belief.
- It is seen standing until told, and opposite keys cancel.
  [`the_rooms_walk_is_seen_standing_until_told_and_opposite_keys_cancel`]
- It is seen going diagonally and stopping at walls without sliding.
  [`the_rooms_walk_is_seen_going_diagonally_and_stopping_at_walls`]
- It is seen going up and down the bed and both steps.
  [`the_rooms_walk_is_seen_going_up_and_down_the_bed_and_both_steps`]

#### R7: The binary picks its frontend at launch (`apps/sundered-sight/tests/launch.rs`)
- With no `--frontend`, it is Bevy, and every argument after the program name is passed
  on. [`without_a_choice_the_frontend_is_bevy`]
- `--frontend bevy` picks Bevy, and is taken out of what is passed on, wherever it comes.
  [`the_frontend_flag_picks_it_and_is_not_passed_on`]
- An unknown name is an error that names it and the names known.
  [`an_unknown_frontend_is_an_error`]
- `--frontend` with no name, or given twice, is an error.
  [`a_missing_or_repeated_frontend_is_an_error`]

#### R8: The world's errors say why (`crates/game-sim/tests/world.rs`)
`SpawnError` and `WorldError` are `std::error::Error`s whose message says why, so `game`
shows them as words, not as their `Debug` form (owner, 2026-12-28, from this step's review).
[`the_worlds_errors_say_why`]

### Done when
- The tests of every headless crate and the tooling pass, and clippy is clean.
- CI builds and tests the client and the binary.
- `cargo run -p sundered-sight` plays as before, and the showcase stills match `main`'s.
- `engines/bevy-spike` is gone, and `git grep -n "THROWAWAY until 3a.5"` finds nothing.

## 3a.6 The room in 3D
The room is drawn in 3D: each region's whole sampled volume becomes a mesh, lit by a
directional light, seen through a third-person camera that orbits the character. The game plays as
before, with the keys moving the character relative to where the camera faces.

### Settled at its start (owner, 2026-12-28)
1. **Who writes what:** as in 3a.5. The agent writes this section, any Decisions, the red
   tests and every tooling move; the owner writes the code, unless they ask the agent to.
   Each step is pushed on its own, so the owner can review it before the next.
2. **A third-person camera that orbits the character,** in place of the fixed isometric
   view the roadmap had. It is a perspective camera that follows the character:
   right-drag orbits it (its pitch clamped), the scroll wheel zooms. WASD move relative to
   the way it faces: the client turns the keys' direction by the camera's yaw before it
   sends the command, and `keys::command_from` takes that yaw, so tests and captures pass
   it explicitly. It starts south of the character looking north, so W is north at the
   start, as spec 0004, the room scenario and R6 assume. V toggles first person: the
   same camera at the character's eye height (about 1.7 m for its 1.8 m body), at no
   distance, with the marker hidden, sharing the orbit's yaw so movement is unchanged. It
   always starts in third person, and no scenario presses V. It is kept to those
   controls, marked `THROWAWAY until #116` (designing the camera properly). *Risks:* the camera
   ends up behind a 2 m wall and hides the character (warning sign: a still or a session
   without the marker); it grows piecemeal (warning sign: smoothing or collision added
   here, or its code outgrowing the mesher); perspective makes the steps' heights hard to
   read (warning sign: the stills don't tell 0.5 m from 1 m); first person looks too
   coarse at 0.25 m sight to be of use (warning sign: V is never pressed), or a view
   grows its own settings (warning sign: a per-view field of view or head bob).
3. **The full mesher, brought forward from #58** (owner, 2026-12-28, after the mock-up
   "Room meshes compared"). Each region's whole sampled volume is meshed, not only its
   tops, so caves and overhangs show from the start and no top-surface mesher is built
   to be thrown away. *Risks:* 3a.6 grows past one
   sitting's review (warning sign: the mesher's PR alone is larger than 3a.4's); the
   mesh costs more than the frame can afford once the world grows (warning sign: a
   region's rebuild shows in the frame time).
4. **By uniform Dual Contouring, from a two-sample apron** (Decision 0117-1). Each cell
   the surface crosses gets the vertex that best fits the planes through its crossings, so
   steps and walls on the grid stay sharp and slopes smooth; each quad takes the look of
   its edge's solid end, flat-shaded. A region's volume grows to 20³ for the normals'
   central differences. Its limit, a wobble where a sharp edge doesn't sit on the grid,
   is accepted; simplification, Hermite data and level of detail are #118.
5. **The mesher's own crate, proved against the client by a spike** (owner, 2026-12-28).
   Speed is the owner's first concern, so two meshers are built in parallel on their own
   branches, each by an agent, and the faster one that passes the same checks is kept:
   - **A, in the client:** Dual Contouring writing Bevy's mesh buffers directly, in
     `bevy-client`.
   - **C, its own crate:** a headless `crates/surface` that turns a `SampledVolume` into a
     plain `Surface`, which the client copies into a Bevy mesh.

   Both start from one base branch, which holds the two-sample apron (Decision 0117-1) and
   a separate crate, `crates/mesh-cases`, so neither mesher shapes the benchmark. It
   depends only on `form` and `quantities`, and gives the benchmark geometry as sampled
   volumes (the room, rolling hills with a ramp and a cave, a gyroid as the worst case, and
   regions all air or all solid), and the checks every mesher's output must pass. Both
   branches carry the same benchmark in `bevy-client`, from sampled volume to Bevy mesh for
   every case; C also benchmarks its crate alone. The owner runs both on their machine.
   *Budget:* a region's rebuild under 1 ms, so a dozen regions can change in a frame. On
   these branches the agents write the code (the owner's choice for this spike). *Risks:*
   the benchmarks are noisy (warning sign: a 30% swing between runs of the same code;
   guard: compare on one machine, by hand, never as a CI gate); the cases aren't the real
   content (warning sign: real terrain slower than the gyroid's bound; then add it as a
   case); the agents can't compile Bevy in a cloud session, so A's code and C's copy into
   Bevy are first built in CI (warning sign: a branch stuck red in CI).
   **Outcome** (owner, 2026-12-28; Decision 0117-2): C, `crates/surface`. It was faster on
   every surface, 254 µs a region for the gyroid with its early exit for empty regions
   (2.7 µs), against A's 510 µs and 9.2 µs.

### The mesher on trial: what both spikes must meet
Both branches start from `feature/mesh-benchmarks` (the two-sample apron and
`crates/mesh-cases`) and give the client the same entry point, so one benchmark and one set
of checks fit both:

| Item | Shape |
|---|---|
| `bevy_client::terrain_mesh(&SampledVolume) -> bevy::mesh::Mesh` | The region's whole surface (Decision 0117-1): `POSITION` in Bevy's axes (world x, z, −y; Y up) in metres, as `f32`; `NORMAL`, each face's own; `COLOR`, the look's colour as linear light (`Earthy` sRGB 0.62, 0.42, 0.24, linear 0.342, 0.147, 0.047; `Stony` sRGB 0.78, 0.78, 0.74, linear 0.571, 0.571, 0.507; alpha 1); four vertices a quad, their own, and `u32` indices, two triangles a quad. A region with no surface gives a mesh with no vertices. |

A spike's tests turn that mesh back into `mesh_cases::Triangle`s (world axes, the look its
colour names) and check every case with `mesh-cases`.

#### Spike C's own crate: `surface`
C meshes in `crates/surface`, a headless crate depending only on `form` and `quantities`
(`mesh-cases` and `criterion` for its tests and benchmark), and `terrain_mesh` copies its
`Surface` into Bevy's buffers. Its tests (`crates/surface/tests/surface.rs`) are M1's six
checks on its `Surface`s, plus the layout the client relies on.

| Item | Shape |
|---|---|
| `surface::Surface::of(&SampledVolume) -> Surface` | The region's whole surface by uniform Dual Contouring (Decision 0117-1): a quad for each edge that starts at one of its own samples and crosses the surface, facing from solid into air. Empty for a region of only air or only solid, or past the world's limit |
| `Surface::points(&self) -> &[SurfacePoint]` | Four a quad, in order around it |
| `Surface::normals(&self) -> &[SurfaceNormal]` | One a point: its quad's own, across its diagonals |
| `Surface::looks(&self) -> &[Look]` | One a quad: the look of its edge's solid end |
| `Surface::indices(&self) -> &[u32]` | Six a quad, two triangles among its own four points, counter-clockwise from the front; cut across whichever diagonal keeps both facing the quad's way |
| `Surface::into_parts(self) -> SurfaceParts` | Its buffers moved out: public fields `points`, `normals`, `looks`, `indices` |
| `SurfacePoint::metres(self) -> [f32; 3]` | World axes (x, y, z; Z up), metres, absolute |
| `SurfaceNormal::components(self) -> [f32; 3]` | World axes, unit length |
| `form::SampledVolume::get(&self, i, j, k) -> Option<VolumeSample>` | The sample `i`, `j`, `k` steps from the sampled bounds' minimum (0 to 19), as `sample_at` gives it; `None` past the last |

#### M1: The mesh is the terrain's surface (`frontends/bevy-client/tests/terrain_mesh.rs`)
For every case, the regions' meshes taken together:
- are closed, with no seam left open between regions [`every_case_is_closed`];
- draw no triangle twice, so no seam is drawn by both regions
  [`no_triangle_is_drawn_twice`];
- lie on the surface: every triangle's centre within half a spacing (0.125 m) of it
  [`every_face_lies_on_the_surface`];
- look like the solid behind each face, for all but 1% of the triangles at most: behind its
  centre or one of its corners, so a face across a junction of two looks may take either
  [`every_face_looks_like_what_is_behind_it`];
- keep the room's sharp corners: a vertex within 0.01 m of each of `Case::Room`'s
  [`the_rooms_sharp_corners_are_kept`];
- draw nothing for a region of only air or only rock [`a_region_without_a_surface_draws_nothing`].

#### M2: The mesh is fast enough (`frontends/bevy-client/benches/mesh.rs`, by hand)
A criterion benchmark, the same file on both branches, times `terrain_mesh` for every
region of each case, its volumes built once outside the timing, and reports each case's
time a region. *Budget:* under 1 ms a region for the gyroid, the worst case, on the owner's
machine. C also benchmarks its crate alone (`crates/surface/benches/surface.rs`), so the
copy into Bevy's mesh is seen apart from the meshing.

### The room drawn
`surface`'s meshes replace the 2D tiles (Decision 0117-2). Each place belief is drawn as
its region's mesh, lit by a directional light, and the character's presence as a 3D marker.
The 2D sprites, their tiles and their screen maths go, with their `THROWAWAY until 3a.6`
markers. The camera is settled point 2's, marked `THROWAWAY until #116`.

#### D1: The keys walk the way the camera faces (`frontends/bevy-client/src/keys.tests.rs`)
`keys::command_from(&ButtonInput<KeyCode>, facing: Direction) -> Command`: the keys' own
directions (W forward, D right) turned so forward is `facing`.
- Facing north, the keys move as they always have (spec 0004's tests, now given north).
- Facing east, W walks east and D walks south [`the_keys_turn_with_the_camera`].

#### D2: The camera (`frontends/bevy-client/src/camera.tests.rs`)
- It starts south of the character and above it, facing north
  [`the_camera_starts_south_and_above_facing_north`].
- Dragging turns it around the character, a quarter turn right facing east, and its pitch
  stays between its limits, never under the floor or over the top
  [`dragging_orbits_and_the_pitch_is_held`].
- Scrolling zooms, between 2 m and 25 m [`scrolling_zooms_within_limits`].
- V looks from the character's eyes, 1.7 m up, facing the same way, and V again goes back
  [`v_looks_from_the_eyes_and_back`].

#### D3: The room in 3D (by hand, and the showcase)
- `cargo run -p sundered-sight` shows the room's floor, walls, steps and bed in 3D, the
  character on the floor as a marker, and the walk plays as before from the start view.
- The showcase captures the room's scenario from the start view, in 30 frames on CI's
  software renderer. Its stills change from 2D to 3D.

## Throwaway, by step
Marked `THROWAWAY until <step>` where it is written (`CLAUDE.md`):
- **3a.2:** sight seeing everything in the room exactly, until slice 4 (Decision 0023-1).
- **3a.3:** the spike's room and tiles keep their markers, now pointing at 3a.4 and 3a.5.
  The spike building the world, the character and the session, until 3a.5. `host`
  resending the whole view, until Step E (Decision 0020-2, #78).
- **3a.4:** 2D sprites drawn from region tops at tile centres, until 3a.6. The stand-in
  `Look` mapped from material in sight, until 3b.1. `World::fill`, until Step E. `Shown`
  sending only what changed but resending every region after any change, until Step E
  (#78). The room kept in the spike, until 3a.5.
- **3a.5:** the room, the character's physique and its spawn point as code in `game`, until
  3b.1's content as data (#109). They are public only so `game`'s walk test (R5) builds
  the same world; with content as data, that test builds its world from the content `game`
  loads, and the three functions go.
- **3a.6:** a fixed-size character marker, until slice 4. The orbit camera, until the camera is designed properly (#116).

When 3a is done, `git grep -n "THROWAWAY until 3a"` finds nothing.

## Showcase moments
- **Still (3a.5):** unchanged from spec 0004, from the `sundered-sight` binary.
- **Still (3a.6):** the room in 3D, with the character on its floor. Its PR checks
  that 30 frames are enough on CI's software renderer.

## Out of scope
- Appearance, touch, knowledge and belief beyond "what I last saw": 3b.
- Sight limited by distance, light or walls: slice 4.
- Sending only what changed, and chunked terrain: Step E (#78).
- Full terrain meshes with overhangs: #58.
- Bodies driving movement, postures, goals and drivers: #57, #74, #75, #76.

## Done when
Every step has merged, the game runs from `cargo run -p sundered-sight` in 3D, nothing is marked
`THROWAWAY until 3a`, and this spec's status is `green`.
