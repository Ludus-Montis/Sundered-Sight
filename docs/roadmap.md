# Roadmap after terrain

Agreed 2026-12-18; the reasons are in Decision 0009. This revises the order of handover §10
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
- **Slice 2:** settled in spec 0004, with Decisions 0009 (simulation time) and 0010
  (entities and movement that follows the ground).
- **Slice 3:** what touching teaches and how abilities shape it are settled (Decisions
  0018-1 and 0018-2). Still open: which material plays the soft "stone" ("chalk" is a
  placeholder), and the shape of the `api`/`play`/`perception` split.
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
  perceived pose. The sim keeps a coarse body (a few shapes per limb, in the physics
  adapter); cloth, secondary motion and IK polish stay in the frontend and never feed
  back. A hit decided by the renderer would break determinism (frame rate, Bevy vs
  Fyrox giving different fights) and need truth the frontend must not see.
- **Learning names.** Touch can't name the soft stuff; study, teaching or written records
  can attach a name ("chalk") to the unnamed concept slice 3 creates (Decision 0018-1).
- **Learning to see the difference.** With practice, a character notices a visual cue
  (chalk is paler) and tells the two apart by sight: knowledge gating what sight reports,
  built on the ability model (Decisions 0018-1, 0018-2).
- **Abilities that change.** Modifiers (gloves, numbness, injury) and growth through
  practice slot in behind the one "effective ability" function (Decision 0018-2).
- **Feeling the ground underfoot.** Walking over soft ground could reveal it without a
  deliberate touch; left out of slice 3 so that touch stays a choice.
- **Traces are simulation truth.** An action is an event that characters present may
  observe, and it can also leave something behind that lasts: tracks in mud, a scent, a
  carving, something out of place. Traces are features in the world, not frontend
  decoration, so a character who wasn't there can still find, follow and misread them.
  Perception decides what a character notices; the frontend draws only that. Each kind
  of trace lasts on its own timescale and conditions act on it: rain washes tracks out of
  mud while a carving in stone lasts, wind moves a scent. Traces also act on each other:
  new tracks over old ones blur them rather than lying on top, so one person's trail on
  a quiet path is easy to follow and the same trail across a busy town square is not.
  The sim keeps only what causes things (where, made by what, direction, strength,
  when), in a bounded store where traces fade and merge; the frontend adds the visual
  detail and nothing flows back. New kinds of trace and new conditions must slot in as
  rules, not special cases. Open question: a trace may need no new type, only a record
  of where, when and made by what, with true properties read through the same
  sense-to-evidence path as materials (Decision 0018-2); fading, conditions and blurring
  would then be rules over its properties and its medium's (a carving lasts because
  stone does). Wanted when a slice needs following or reading signs.
