# Decision 0020-2: Frontends drive a session and apply its updates by id

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none

> Superseded in part by Decision 0095-1: the command is `Move(Direction)`, with `Stop`; facing follows the last move.
> Superseded in part by Decision 0095-3: updates are `Add`, `Change` and `Remove`; `play` blends positions, and `advance` accumulates real time with a cap.
> Superseded in part by Decision 0130-3: there is no `Touch` command; the body feels what it meets.

## Decision
A frontend talks to the game only through `api::Session`:
- `command(Command)`: what the player tells their character. Slice 3 needs `Walk(Direction)`,
  `Stand` and `Touch`. Touch acts on the surface in front of the character, which faces
  the way it last walked.
- `advance(elapsed)`: how much real time has passed. `play` turns it into whole ticks and
  steps the world (Decision 0016-1); pausing is not advancing.
- `updates()`: what changed in the character's view since the last call, keyed by stable
  ids: perceived things and terrain regions added, changed or removed, plus messages such
  as "it's soft".

The API is shaped as a stream of changes from the start, but `play` resends the whole view
on every call for now. The client always applies updates by id: spawn, update, despawn.
When the world grows, `play` sends only what changed, and terrain regions follow Step E's
chunks; the client doesn't change.

A frontend can be tested against a fake `Session`, with no simulation at all.

## Rationale
A trait is the one thing the client and the game binary share (Decision 0020-1). A
snapshot is simplest for one room, but changing a client from snapshots to deltas later is
friction in every frontend; a delta-shaped API whose first implementation resends
everything puts the later work in one place, `play`. Bevy already works by entity, so
applying updates by id costs little. Real time stays out of the simulation: `play` is the
caller that decides when to step.

## Alternatives
| Option | Reason rejected |
|---|---|
| A full snapshot from `view()` | Simple now, but every client changes when worlds outgrow it |
| Deltas computed properly from the start | Diffing work no room-sized slice needs |
| The frontend calls `step()` at a fixed rate | Puts the tick rate in every frontend |
| Touch at a clicked point | Needs picking in every frontend; facing is enough for walls |

## Consequences
- `api` defines `Session`, `Command`, the update and id types, and messages; it depends only
  on `quantities`.
- Characters gain a facing, updated by walking.
- Presentation tests use a fake session.
