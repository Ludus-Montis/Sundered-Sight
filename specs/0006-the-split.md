---
status: draft
---

# Spec 0006: The split

Roadmap step 3a. The same game as spec 0004 (WASD walks a character around spec 0003's
room, up the steps, stopped by walls), now built from the crates of Decision 0020-1 and
driven through the `api::Session` of Decision 0020-2. Perception believes what it sees,
and the client draws only from `updates()`, never from the truth. By the end, the room is
drawn in 3D: each terrain region carries a sampled volume, which `bevy-client` meshes as a
continuous top surface (a heightfield) under a fixed orthographic isometric camera
(Decision 0047). Spec 0003's throwaway adapter goes, and `bevy-spike` retires into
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
| **3a.2 Sight of creatures** | The same game | `crates/observation` (`Observation`, its subject, tracking handles, perceived positions); a sight sense in `game-sim` that reports every creature in the room | — |
| **3a.3 The session drives the character** | The same walk, drawn from `updates()`; the keys send commands and the spike calls `advance(elapsed)` | `crates/perception`, `crates/api` (`Session`, commands, updates, ids), `crates/play` (one player's session); a CI test of the crate boundaries | The spike's `Sim` resource and its reads of `World` |
| **3a.4 Terrain from updates** | The same tiles, drawn from terrain-region updates | Sight of terrain as a sampled volume per region; regions in perception and in updates; the client finds each region's top surface | Spec 0003's adapter (`terrain_view/`) |
| **3a.5 Client and game** | The same game, run with `cargo run -p game` | `bevy-client` (a library behind `api`) and `game` (the binary that builds the session); release, build-key, packaging, CI and showcase tooling follow the new binary | `engines/bevy-spike` |
| **3a.6 Isometric 3D** | The room in 3D under a fixed orthographic isometric camera: steps, walls and the raised bed show their shape; the character is a 3D marker | A heightfield mesh per region, a directional light, and the conversion from the world's Z-up axes to Bevy's | The 2D sprites and their screen maths |

3a.3 to 3a.6 each end in something to run. 3a.1 and 3a.2 change nothing on screen, but the
game still runs, which shows nothing broke.

## Settled
1. **The step order** above (owner, 2026-12-21).
2. **Strict rules for every headless crate** (owner, 2026-12-21; Decision 0080):
   `quantities`, `observation`, `game-sim`, `perception`, `api` and `play` share
   `game-sim`'s lints, size limits, mutation testing, complexity review, pre-commit tests
   and cloud-session builds. `bevy-client` and `game` keep the spike's looser rules. Each
   crate gets them in the PR that creates it.

## Open, settled at the start of each step
Each with the agent's current recommendation, for the owner to accept or change then.

| Step | Choice | Recommendation |
|---|---|---|
| 3a.2 | How often sight runs | Creatures every tick; terrain only when it changes (once, in 3a). Never per frame, which would tie beliefs to frame rate |
| 3a.3 | The command's name: `Walk` (Decision 0020-2) or `Move` (the means-neutral intent of spec 0004) | `Command::Move(Direction)` and `Stand`; `Touch` waits for 3b.2. Needs a Decision superseding that line of 0020-2 |
| 3a.3 | How `advance(elapsed)` becomes ticks | Accumulate real time (`std::time::Duration`), step one tick per 1/30 s, carry the remainder, and cap one call at about 0.25 s |
| 3a.3 | What perception believes | The latest observation of each handle, replacing the last |
| 3a.3 | How Bevy holds the session | `trait Session: Send + Sync`, kept in a resource |
| 3a.4 | What a terrain region is before chunks (#78) | Fixed 4 m × 4 m columns of the world, with an id from their index |
| 3a.4 | What a region's sampled volume holds | A signed distance per sample, plus appearance, so tops land between samples and full meshing (#58) can use it unchanged |
| 3a.4 | How terrain fits the one observation path (Decision 0021-1) | An observation whose subject is a place, carrying the volume |
| 3a.4 | Colours before appearance (3b.1) | A temporary mapping from material to appearance in sight |
| 3a.5 | Where `bevy-client` and `game` live | `frontends/`; not a root `game/`, which the showcase job unzips into |
| 3a.5 | What the client depends on | `api` and `quantities` |
| 3a.5 | Who builds the room and the character | `game`, the composition root, which then also depends on `game-sim` |
| 3a.6 | Smoothing between ticks | None, as in the spike today |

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

## Throwaway, by step
Marked `THROWAWAY until <step>` where it is written (`CLAUDE.md`):
- **3a.2:** sight seeing everything in the room exactly, until slice 4 (Decision 0023-1).
- **3a.3:** the spike's room and tiles keep their markers, now pointing at 3a.4 and 3a.5.
  `play` resending the whole view, until Step E (Decision 0020-2, #78).
- **3a.4:** 2D sprites drawn from region tops, until 3a.6. Material standing in for
  appearance, until 3b.1. The room kept in the spike, until 3a.5.
- **3a.6:** the top-surface mesher, until Step E (#58). A fixed-size character marker,
  until slice 4.

When 3a is done, `git grep -n "THROWAWAY until 3a"` finds nothing.

## Showcase moments
- **Still (3a.5):** unchanged from spec 0004, from the `game` binary.
- **Still (3a.6):** the room in 3D, with the character on its floor. Its PR checks
  that 30 frames are enough on CI's software renderer.

## Out of scope
- Appearance, touch, knowledge and belief beyond "what I last saw": 3b.
- Sight limited by distance, light or walls: slice 4.
- Sending only what changed, and chunked terrain: Step E (#78).
- Full terrain meshes with overhangs: #58.
- Bodies driving movement, postures, goals and drivers: #57, #74, #75, #76.

## Done when
Every step has merged, the game runs from `cargo run -p game` in 3D, nothing is marked
`THROWAWAY until 3a`, and this spec's status is `green`.
