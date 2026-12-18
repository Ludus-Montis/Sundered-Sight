# Roadmap after terrain

Agreed 2026-12-18; the reasons are in Decision 0006. This revises the order of handover §10
from Step E onward. Steps A–D stand as written. Each slice ends in something the owner can
run, and gets its own spec when it starts.

The slices grow one small dungeon room. Its walls and floor are built from terrain fills.

| # | Slice | What the player sees | New pieces |
|---|---|---|---|
| 1 | **E½: draw the terrain** | A small `Terrain`'s top surfaces as coloured tiles in the Bevy spike | A throwaway adapter, clearly marked as not the observation API |
| 2 | **A character in the room** | A character walking around a room built from fills | Entities, continuous movement over surfaces, a fixed-step clock, a displacement type |
| 3 | **The stone that's soft** | Two patches that both look like stone; touching one shows it's soft, and the character remembers it | Appearance separate from material, character knowledge and belief, a touch action, the `api`/`play`/`perception` split |
| 4 | **Something in the dark** | A creature perceived from silhouette to shape to identity, by distance and what the character knows | Creatures, level of perceived detail, recognition |
| 5 | **Then choose** | — | Combat, locks and objects, blocked views with out-of-date memory, or excavation and deposition (Step E) |

## Open, to settle in each slice's spec
- **Slice 2:** how long a clock tick is; the displacement type (Decision 0003 expects one);
  how entities are stored inside the simulation; whether movement follows surfaces or uses
  physics.
- **Slice 3:** what touching teaches: a belief about one place, or a distinction that
  changes how every similar patch is seen. Which material plays the soft "stone".
- **Slice 4:** the perception model from silhouette to detail follows the owner's Abhelm
  design, which isn't in this repository yet.

## Deferred
Still deferred, as before: surface normals, surface cover, a limit on `fill` size,
`Display`/`Error` for errors, `Eq`/`Ord` for spatial values, property tests, fixed point,
trimming Bevy's features, a Fyrox CI job, a local hook rejecting merge commits. Physics
(§7), NPC lives, planes and manifestation (§8) wait until a slice needs them.
