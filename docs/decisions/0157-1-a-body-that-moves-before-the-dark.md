# Decision 0157-1: After 3b, a body that moves, then combat, then the dark

- **Status:** accepted
- **Date:** 2026-12-30
- **Supersedes:** in part, Decision 0009's order of slices (the roadmap after terrain): slice 4
  was "something in the dark", and becomes slice 6. Decisions 0023-1 and 0023-2 stand, for
  slice 6.

## Decision
1. **Slice 4 is a body that moves** (owner, 2026-12-30), in four steps:
   - **4.1 Physics:** a physics engine behind the movement seam, deterministic and kept to its
     side of the boundary (#28, #51). The capsule falls and jumps.
   - **4.2 A mannequin:** anatomy as data, a few parts (torso, head, arms, legs) with sizes and
     joints, drawn as simple shapes in place of the capsule. The body's extent comes from its
     parts, and senses move onto parts (#141).
   - **4.3 Postures:** running, crouching and crawling, by arranging the parts (#74).
   - **4.4 Hands:** reaching on purpose (#140), mantling and climbing.
2. **Anatomy starts simple** and gains detail only as a move needs it. The body's pose is the
   simulation's truth, and the client draws it. Real models come later, skinned over the
   same skeleton, and change only how the body is drawn.
3. **The room grows by content fills alone:** a long run, a crawl-height tunnel, a trench,
   ledges and a tall wall. No building tool yet (#156).
4. **Slice 5 is combat:** a second creature with a minimal mind, blows landing on body parts,
   and what hardness and edges do (#89).
5. **Slice 6 is "something in the dark"** as Decisions 0023-1 and 0023-2 settle it. Where an
   earlier Decision or a code marker says "slice 4" of light, acuity, recognition or making
   out more, it means slice 6. The code's markers say so from this PR.
6. **3b.3b finishes as settled** (spec 0130) before slice 4 starts.

## Rationale
"All that can be done is move a capsule around a small room" (owner). Three slices went into
how surfaces look and feel. They pay off once there is something to do with them, such as a
quest to fetch coal by description, but bodies, movement and combat give the most gameplay
now. Physics comes first because jumping, falling, climbing and impacts all rest on it.
Anatomy comes before mantling and climbing, which need hands. The room as boxes can show
every move.

## Alternatives
| Option | Reason rejected |
|---|---|
| Keep "something in the dark" as slice 4 | More perception before there is anything to do |
| Movement in a larger hand-built level first, bodies later | Mantling and climbing look wrong on a capsule; the room grown by fills is enough |
| A body first, physics later | Postures and hands would be built on movement physics then replaces |
| A building tool before slice 4 | The room as boxes shows every move slice 4 needs (#156 captures it) |
| Trim 3b.3b to its knowledge | The owner keeps it as settled |

## Premortem
Six months on, this has failed. Why?
- **The slice is too big to feel like progress.** *Warning sign:* weeks before the capsule
  changes. *Guard:* 4.1 alone ends playable, jumping the trench.
- **The physics engine fights determinism or the boundary.** *Warning sign:* the same inputs
  giving different positions, or rules in the engine's callbacks. *Guard:* slice 4's spec
  settles the boundary first, with a determinism test like spec 0004's.
- **Animation gets ahead of the simulation.** *Warning sign:* blending and IK in the client
  while the simulation knows nothing of limbs. *Guard:* point 2: the pose is truth.
- **Anatomy becomes a deep simulation before anything reads it.** *Warning sign:* bone
  densities and muscle tables that no rule reads. *Guard:* each part carries only what a
  rule reads (Decision 0130-6).
- **Box fills can't make a good climbing wall.** *Warning sign:* climbing that's only a stair.
  *Then:* the building tool (#156) comes forward.
- **The perception work goes stale while unused.** *Warning sign:* slice 6 finds 3b's kinds no
  longer fit. *Guard:* combat's creature is met through the same senses and kinds.

## Consequences
- `docs/roadmap.md` lists slices 4 to 7 as above, with slice 4's steps.
- Slice 4 gets its own spec when it starts, settling the physics engine and anatomy's shape.
- Code markers of the dark say slice 6; the marker for a second creature says slice 5.
