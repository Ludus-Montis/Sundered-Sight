# Decision 0016-2: Entities are ids behind `World`, and move by following the ground

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none

> Superseded in part by Decision NNNN-1: the intents are `Stop` and `Move(Direction)`.

## Decision
1. **Entities.** `World` owns the terrain, the clock and its entities. An entity is an
   opaque `EntityId`; its records sit in a `BTreeMap` that never leaves `World`. Callers
   ask by id ("position of X"). An ECS may replace the inside later, if it iterates in a
   deterministic order.
2. **Intents.** An entity keeps an intent (`Stand`, `Walk(Direction)`) until it is
   replaced; each step applies it. Click-to-move, pathfinding or turn-based actions would
   sit on top and produce intents.
3. **Movement follows the ground.** A character is a point at its feet with a height, a
   step height and a walking speed. Each step it moves horizontally by speed × one tick,
   onto the highest surface within its step height up or down, if its height fits under
   whatever is above. Otherwise it stays put. Drops deeper than the step height are
   refused. No falling, jumping, momentum, sliding along walls, or collisions between
   entities yet.
4. **Movement vocabulary.** `WorldDisplacement` (the signed offset Decision 0003
   expected), `Direction` (a unit vector) and `Speed` (metres per second) are the
   simulation's types for motion. A physics engine, if one comes, works behind them.

## Rationale
Ids in a map are tiny, deterministic and give the future API something to name, without
an ECS dependency for a handful of entities; the facade keeps the swap local. Following
the ground is small and exactly testable, and enough to walk a room.

Falling and jumping fit later as a second state (in the air, with a vertical speed and
gravity), landing on a surface found along the whole path of a tick, not just its end. Only
the "drops are refused" rule and its test would change. Rapier's character controller has
the same step-height and slope rules, so it could replace the inside of movement while the
acceptance tests stay as they are.

The types stay with a physics engine because they are the boundary: Rapier's own types
(nalgebra, usually `f32` in a local frame around the active area) stay inside one adapter.
Intents, AI, perception and rules need directions, distances and speeds that physics never
sees.

## Alternatives
| Option | Reason rejected |
|---|---|
| One `character` field on `World` | Rewritten in slice 4, when creatures arrive |
| An ECS crate now | A dependency and indirection a handful of entities don't need |
| Own physics (velocity, gravity, collision) now | Much more to build before anything is playable |
| Rapier now | A large dependency, and collision shapes extracted from the density terrain, before a slice needs either |
| Commands applied once instead of lasting intents | Every frame would resend "keep walking"; replays would grow |

## Consequences
- `game_sim::world` holds `World`, `EntityId`, `Intent`, `Physique`; `game_sim::motion`
  holds `Speed`; `game_sim::spatial` gains `WorldDisplacement` and `Direction`.
- Entities update in ascending id order each step.
- A wall thinner than one tick's travel could be walked through; a swept check comes with
  falling.
