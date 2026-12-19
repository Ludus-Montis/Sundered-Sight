# Roadmap after terrain

Agreed 2026-12-18; the reasons are in Decision 0009. This revises the order of handover §10
from Step E onward. Steps A–D stand as written. Each slice ends in something the owner can
run, and gets its own spec when it starts.

The slices grow one small dungeon room. Its walls and floor are built from terrain fills.

| # | Slice | What the player sees | New pieces |
|---|---|---|---|
| 1 | **E½: draw the terrain** | A small `Terrain`'s top surfaces as coloured tiles in the Bevy spike | A throwaway adapter, clearly marked as not the observation API |
| 2 | **A character in the room** | A character standing, then walking, in a room built from fills | Entities, continuous movement over surfaces, a fixed-step clock, a displacement type |
| 3 | **The stone that's soft** | Two patches that both look like stone; touching one shows it's soft, and the character remembers it and doubts the rest | Appearance separate from material, the `api`/`play`/`perception` split, a touch ability, character knowledge and belief |
| 4 | **Something in the dark** | A creature perceived from silhouette to shape to identity, by distance and what the character knows | Creatures, level of perceived detail, recognition |
| 5 | **Then choose** | — | Combat, locks and objects, blocked views with out-of-date memory, or excavation and deposition (Step E) |

## Slices 2 and 3 in steps
The intent of slices 2 and 3 together (agreed 2026-12-19): a character in the world who can
move, touch, and discern something new about a terrain they didn't know. The owner split
them into five steps, one PR each, each ending in something to see.

| Step | What the player sees | New pieces |
|---|---|---|
| **2.1 The character stands** | The character standing on the room's floor; the forest clearing is gone | Simulation time, `World`, entities, spawning onto the ground (spec 0004, #16) |
| **2.2 The character walks** | WASD walks it over the floor and up the steps; walls and drops stop it | Displacement, direction, intents, movement that follows the ground (spec 0004, #37) |
| **3.1 What things look like** | The room drawn by appearance: rock and the soft material look alike | Materials with true properties (hardness first) and an appearance; the soft material in one wall; the `api` the frontend reads, never a `Material`, replacing spec 0003's adapter; sight as a stub that sees the whole room |
| **3.2 Touch** | A key touches the wall the character faces, and shows what it felt | Touch as an ability with a fixed acuity per entity, returning evidence (Decision 0018-2); the character faces the last direction it walked (Decision 0038) |
| **3.3 Touch teaches** | The touched patch shown as soft; every other stone-looking patch shown as uncertain | Knowledge (concepts) and beliefs (candidate sets per remembered place), updated from touch evidence (Decision 0018-1) |

Sight stays a stub until slice 4: the character sees the whole room, and sight reports
appearance only, so rock and the soft material look the same (Decision 0018-1).

## Open, to settle in each slice's spec
- **Slice 2:** settled in spec 0004, with Decisions 0016-1 (simulation time) and 0016-2
  (entities and movement that follows the ground).
- **Slice 3:** what touching teaches and how abilities shape it are settled (Decisions
  0018-1 and 0018-2), and touch acts along the last direction the character walked
  (Decision 0038). Still open: which material plays the soft "stone" ("chalk" is a
  placeholder), and the shape of the `api`/`play`/`perception` split, for step 3.1's spec.
- **Slice 4:** the perception model from silhouette to detail follows the owner's Abhelm
  design, which isn't in this repository yet.

## Deferred
Still deferred, as before: surface normals, surface cover, a limit on `fill` size,
`Display`/`Error` for errors, `Eq`/`Ord` for spatial values, property tests, fixed point,
trimming Bevy's features, a Fyrox CI job, a local hook rejecting merge commits. Physics
(§7), NPC lives, planes and manifestation (§8) wait until a slice needs them.

## Captured for later
Ideas agreed in discussion, to pick up when a slice needs them. Each becomes a Decision then.
- **Turn mode** sits on top of real time with pause: the caller steps until the player must
  decide. The whole world waits; no entity pauses on its own (Decision 0009).
- **Falling, jumping and momentum** extend movement that follows the ground with a second
  state, in the air, with a vertical speed and gravity. Landing is checked along each
  tick's whole path. Only the "drops are refused" rule changes (Decision 0010). Sliding
  along walls and collisions between entities come with them or before.
- **A physics engine (Rapier)** works behind the simulation's own motion types, inside one
  adapter, in a local frame around the active area. It needs collision shapes extracted
  from the density terrain. Its character controller could replace the inside of
  movement while the acceptance tests stay.
- **Procedural animation is presentation.** Feet placed on slopes, leaning into turns, a
  limp: the frontend animates from perceived motion the API gives it (direction, speed,
  ground contact and slope, states such as "limping"), in its own maths types.
- **Animation that changes outcomes belongs in the simulation.** Where a body's pose
  decides what happens, such as an active ragdoll whose limb positions decide where a
  hit lands, that pose is simulation truth, not animation. It needs its own Decision on
  how bodies are modelled, likely when combat arrives, and the frontend then shows the
  perceived pose.
- **Learning names.** Touch can't name the soft stuff; study, teaching or written records
  can attach a name ("chalk") to the unnamed concept slice 3 creates (Decision 0018-1).
- **Learning to see the difference.** With practice, a character notices a visual cue
  (chalk is paler) and tells the two apart by sight: knowledge gating what sight reports,
  built on the ability model (Decisions 0018-1, 0018-2).
- **Abilities that change.** Modifiers (gloves, numbness, injury) and growth through
  practice slot in behind the one "effective ability" function (Decision 0018-2).
- **Feeling the ground underfoot.** Walking over soft ground could reveal it without a
  deliberate touch; left out of slice 3 so that touch stays a choice.
