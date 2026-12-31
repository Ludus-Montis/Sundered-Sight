# Decision 0009: Perception slices come before terrain damage

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none (revises the order of handover §10 from Step E onward)

> Superseded in part by Decision 0157-1: after 3b, a body that moves and combat come before the creature perceived from silhouette to identity, which becomes slice 6.

## Decision
After the terrain interface (spec 0002) and the throwaway Bevy slice, the next slices
build a small dungeon room in which the premise shows: **the player sees what their
character believes**. In order: a character moving in the room; two patches that look like
stone, where touching one reveals it is soft; a creature perceived from silhouette to
identity. Excavation and deposition (Step E) come after these, with combat, objects and
blocked views as the other candidates. `docs/roadmap.md` holds the slices.

Both perception slices rest on one model: **what a thing is** (truth), **what it looks
like** right now (appearance), and **what the character takes it to be** (belief, from
their knowledge). Interaction or closer perception gives new evidence, and the belief
changes.

The `api`, `play` and `perception` crates arrive with the soft-stone slice. It's the first
time the frontend must show a belief that differs from the truth, so a contract test that
the frontend can't reach the truth means something.

## Rationale
Nothing yet shows the premise. The soft stone is the smallest slice in which a belief turns
out wrong and interaction corrects it: no AI, combat or terrain change. Creatures reuse the
same model, and lead on to combat.

Putting terrain damage later costs little. The terrain is behind its interface, so
excavation is new methods and tests, not a rewrite. Its debris is meant to become separate
simulated objects (handover §6), which needs the entities these slices bring.

## Alternatives
| Option | Reason rejected |
|---|---|
| Step E (excavation, chunking) next, as in the handover | Infrastructure with nothing of the premise to play; chunking isn't needed for one room |
| An out-of-date map first: memory goes stale after an unseen change | Good, but ordinary fog of war until something changes out of sight; kept as a later candidate, with blocked views |
| Combat first | A large system, mostly not about perception until outcomes depend on what was noticed |
| Split out `api`/`play`/`perception` before any perception slice | Infrastructure with nothing to put through it yet |

## Consequences
- Perception records observations with the time they were made, never permanent facts,
  so terrain change later doesn't break it.
- Slice 2 needs the displacement type Decision 0003 expected, a fixed-step clock and
  entities inside `game-sim`.
- Terrain gains a material that looks like stone but isn't, in the soft-stone slice.
