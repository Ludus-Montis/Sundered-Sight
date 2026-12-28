# Decision 0020-1: Crates and their boundaries for the first perception slice

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none (refines Decision 0001's layout as the handover's §4 crates arrive)

> Superseded in part by Decision 0086-1: senses are their own crate, outside `game-sim`, which only reports its state.
> Superseded in part by Decision 0095-2: a `view` crate holds the character's view; `perception` and `api` depend on it.
> Superseded in part by Decision 0095-4: the crate called `play` here is `host`.
> Superseded in part by Decision 0108-3: the shapes of things are shared in a `form` crate.
> Superseded in part by Decision 0112-1: `bevy-client` lives in `frontends/`, `game` in `apps/`, and the binary is `sundered-sight`; and by Decision 0112-2: a frontend is a trait in `api`, and `game` is a headless library.

## Decision
Slice 3a splits the code into these crates. Each boundary is enforced by what a crate
depends on: Rust code can't name a crate it reaches only indirectly.

| Crate | Holds | Depends on |
|---|---|---|
| `quantities` | Units and spatial types: coordinates, distances, positions, displacements, directions, speeds, durations | — |
| `observation` | Evidence from senses: what sight or touch reports | `quantities` |
| `game-sim` | World truth and rules; its senses turn truth into evidence | `quantities`, `observation` |
| `perception` | Knowledge, beliefs and memory, updated from evidence | `quantities`, `observation` |
| `api` | The `Session` trait, commands and updates (Decision 0020-2) | `quantities` |
| `play` | One player's session: steps the world, feeds perception, builds updates | all of the above |
| `bevy-client` | Bevy presentation, a library | `api` |
| `game` | The binary and composition root: builds a session and hands it to the client | `bevy-client`, `play` |

- **Shared types are shared.** `game-sim`'s `spatial` module and spec 0004's time and
  motion types move into `quantities`. Which crate holds a value says what it means: a
  position in an update comes from the character's beliefs, the same type in `game-sim`
  is truth.
- **Perception never sees the truth.** It doesn't depend on `game-sim`, so it can't name
  `World`, `Terrain` or `Material`, nor return them.
- **The client and the game binary are bound by `api::Session`.** `game` builds a session
  from `play` and passes it as `Box<dyn Session>` to `bevy-client`'s entry point. Only
  `game` names both. A later `fyrox-client` takes the same session.
- **Contract tests.** A tooling test in CI checks the dependency rules above (no game crate
  under `api`, `quantities` or `observation`; no `game-sim` under `perception`, `api` or
  `bevy-client`). A behaviour test checks that before any touch, the updates for a rock
  patch and a soft patch are identical (3b).

Slice 3a makes the split with slice 2's gameplay unchanged: perception believes what it
sees, and the client draws updates instead of reading the terrain. The throwaway adapter
from spec 0003 goes. Slice 3b adds the soft stone (Decisions 0018-1, 0018-2).

## Rationale
The premise needs the frontend unable to reach the truth, and a boundary held by
discipline erodes. Evidence in its own crate lets the simulation produce it and perception
consume it with no dependency between them, which is stronger than a lint and needs no
tooling. Sharing units avoids two copies of every quantity; a type carries no truth by
itself. Doing the client/game split now, rather than when Fyrox arrives, finishes the
boundary in one step. Splitting slice 3 checks the boundary before new rules arrive, and
both halves stay playable.

## Alternatives
| Option | Reason rejected |
|---|---|
| Modules inside `game-sim` | Nothing stops a frontend from reaching the truth |
| `perception` depends on `game-sim`, with a clippy disallowed-types list | Weaker: guards named types, not every path to the truth |
| A check on perception's public API (`exported_private_dependencies`, `cargo public-api`) | Needs unstable Cargo features or a nightly toolchain; the crate layout makes it unnecessary |
| `api` with its own copies of spatial types | Duplicated units, for a distinction the holding crate already makes |
| Keep `bevy-spike` as one binary until Fyrox arrives | Leaves the composition root inside the client; the owner chose to finish it now |

## Consequences
- 3a starts by moving `spatial` (and spec 0004's types) into `quantities`, after PR #16
  merges. `game-sim`'s tests follow the types.
- The released binary becomes `game`: the release workflow, `ci/release/build_key.py` and
  CI's `AREAS` change once, and each new crate gets an area.
- `bevy-spike`'s forest clearing and tile code move into `bevy-client` or go; the spike
  name retires.
- `Session` must be `Send` (and `Sync`, or wrapped) for Bevy to hold it as a resource.
