# Decision 0086-1: The simulation is the physical world; senses and minds sit outside it

- **Status:** accepted
- **Date:** 2026-12-22
- **Supersedes:** in part, Decisions 0020-1 (senses in `game-sim`), 0021-1 (`game-sim`
  implements the senses) and 0021-2 (`game-sim` may use perception for NPC minds)
> Superseded in part by Decision 0095-4: the crate called `play` here is `host`.
> Superseded in part by Decision NNNN-4: the world also reports its terrain, read in bulk.

## Decision
`game-sim` holds the physical world: terrain, creatures, the clock and the rules that
change them. It reports its state, read-only, and owns no senses and no minds.

| Crate | Holds | Depends on |
|---|---|---|
| `game-sim` | The physical world and its rules; reports its state | `quantities` |
| `senses` | The `Sense` trait and each sense, starting with sight: reads `game-sim`'s state and makes observations | `quantities`, `observation`, `game-sim` |

- **Senses read the world from outside.** `World` gains public, read-only state reports,
  such as `creatures()`. Each sense turns that state into observations (Decision 0021-1).
- **Minds sit outside too.** NPC minds (slice 4) are run by `play`, or by a `minds` crate
  once there is more than one kind. Each tick, `play` steps the world, runs the senses,
  feeds perception and, later, has minds choose intents, which the world applies in a
  fixed order (Decision 0021-2's order is unchanged; only where it is driven from moves).
- **The boundary still holds by dependencies.** `perception`, `api` and `bevy-client`
  may depend on neither `game-sim` nor `senses`, which reaches it (the contract test of
  Decision 0020-1 gains `senses`). Only `senses`, `play` and `game` see the truth.
- **Making an observer id.** Rust's orphan rule forbids `senses` from implementing a
  conversion between `game-sim`'s `EntityId` and `observation`'s `ObserverId`. `EntityId`
  exposes its number (`EntityId::number`), and `senses` makes the observer id from it
  (`senses::observer_of`), so `game-sim` never knows about evidence.

## Rationale
The owner wants `game-sim` to contain only what is physically in the world and to report
its state, without bloat. Senses are a way of reading that state, and minds a way of acting
on beliefs; neither is part of the world itself. Keeping them out stops `game-sim` growing
a module for every sense and every kind of mind, and keeps its public API to the world and
its rules. With minds outside, nothing in `game-sim` calls a sense, so `senses` can depend
on `game-sim` without a cycle.

## Alternatives
| Option | Reason rejected |
|---|---|
| A `senses` module in `game-sim` (Decision 0020-1 as written) | Bloats the simulation with ways of perceiving, which aren't part of the world |
| A `senses` crate that `game-sim` depends on, through a read-only view trait defined in `senses` | Needed only if minds run inside `game-sim`; with minds outside, the simpler direction works |
| `game-sim` depends on `observation` to hold the `EntityId`-to-`ObserverId` conversion | Makes the physical world know about evidence |

## Consequences
- `crates/senses` is a headless crate under Decision 0080's rules (lints, size limits,
  mutation testing, cloud-session builds).
- Spec 0006's 3a.2 moves sight and its tests from `game-sim` to `senses`.
- `CLAUDE.md` lists `senses` among the headless crates.
- 3a.3's `play` drives each tick: step, senses, perception.
