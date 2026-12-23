# Decision 0016-1: Simulation time is 30 whole ticks a second, advanced by the caller

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none

> Superseded in part by Decision NNNN-3: `play` blends positions between ticks, not the frontend.

## Decision
The simulation's clock counts whole ticks, 30 to a second: `SimTime` is a point on it and
`SimDuration` a length of it, both integers. The simulation has no notion of real time.
`World::step` advances exactly one tick; whoever drives the simulation (the Bevy spike
now, the `play` layer later) decides when to call it, never how long a tick is. The
frontend draws at its own rate, interpolating between ticks.

The game runs in real time with pause: the caller steps as real time passes, or stops. A
turn mode can come later as the caller stepping until the player must decide. The whole
world waits together; no entity pauses on its own.

Rules are written as durations ("1.5 s"), not tick counts, so the tick length is one
constant.

## Rationale
A fixed step keeps the simulation deterministic and independent of frame time (handover
§7). Keeping real time out of the simulation lets tests run a thousand ticks at once, and
makes pause, turns, fast-forward and replay the caller's choice. 30 Hz is smooth enough
with interpolation and half the cost of 60 Hz. Whole ticks follow Decision 0002.

Pausing single entities would give each its own clock: the world's timeline would split,
and determinism with it.

## Alternatives
| Option | Reason rejected |
|---|---|
| 20 Hz | Movement and collisions feel coarse |
| 60 Hz | Twice the cost for detail no slice needs; revisit if a physics engine wants it |
| Variable step from frame time | Not deterministic; outcomes depend on the machine |
| The simulation runs its own real-time loop | Tests and replay would need real time; a thread can come later inside `play` |
| Turn-based only | Doesn't suit a world that carries on without the player; can sit on top later |

## Consequences
- `game_sim::time` holds `TICKS_PER_SECOND`, `SimTime` and `SimDuration`.
- `SimTime + SimDuration` saturates rather than overflowing.
- Changing the tick rate needs a new Decision, but no rule changes.
