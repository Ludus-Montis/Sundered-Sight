# Decision 0184-9: A biped of twenty-two parts

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** none (settles 4.2's parts, spec 0184)

## Decision
1. **A biped's body is 22 rigid parts on 21 joints** (owner, 2027-01-01, choice C), a tree
   rooted at the pelvis, the part the capsule carries (Decisions 0184-1, 0184-5):
   - the trunk: pelvis, abdomen, lower chest, upper chest;
   - a neck, and the head;
   - each side: collarbone, upper arm, forearm, hand;
   - each leg: thigh, shin, foot, toes.
2. **The joints:** three in the spine (pelvis to abdomen, abdomen to lower chest, lower to
   upper chest); two in the neck (at its base and at the skull); each side a collarbone
   joint on the upper chest, then shoulder, elbow and wrist; each leg hip, knee, ankle and
   toe. Each joint has limits, settled with the parts' content.
3. **The parts are the physical skeleton,** the simulation's truth: each a mass, a size and a
   simple collision shape, the thing hits land on and the gait moves. The client draws what
   it likes over them (#53), so the count is about what moves and collides, not what is
   drawn.
4. **The parts are data.** The list is content, not code, so a part added or merged later is
   a change to content, and other body plans (#186) are other lists.

## Rationale
The owner took C over the recommended A (16 parts) for what its extra parts give: a toe-off
in the walk rather than a flat foot (Decision 0184-7's first risk), shoulders that rise and
reach through collarbones (4.4's overhead swing, and shoulder armour later), and a spine and
neck that bend smoothly into a lean or a look rather than at a hinge. Taking them now keeps
the gait, the limits and 4.3's motors from being tuned twice.

## Alternatives
| Option | Reason rejected |
|---|---|
| A: 16 parts (pelvis, abdomen, chest, head; upper arm, forearm, hand; thigh, shin, foot) | Recommended, and grows into C by content; the owner preferred to have C's extras from the start |
| B: 13 parts (one torso, the hand fused to the forearm) | A lean at one hinge; no wrist for 4.4's grip |

## Premortem
Six months on, this has failed. Why?
- **Too many joints to tune.** The walk takes weeks to look right and 4.2 stalls. *Warning
  sign:* the gait's key poses still being tuned joint by joint late in 4.2. *Guard:* joints the
  gait doesn't drive directly (toe, collarbone, the neck's base, the middle of the spine)
  follow their neighbours by a share, from content. *Then:* lock a joint in content, which
  merges its two parts.
- **Small, light parts jitter in physics.** Toes, the neck and the collarbones weigh a
  fraction of their neighbours, and a solver dislikes large mass ratios across a joint.
  *Warning sign:* feet or the neck trembling at rest in 4.3. *Guard:* content refuses a mass
  ratio across a joint beyond a bound that 4.3's tests set. *Then:* more substeps (point 9),
  or merge the part.
- **Physics costs too much.** 22 bodies is about a third more than the 16 of A, and the
  trial's 14. *Warning sign:* 50 figures past some 10 ms a tick in 4.3's measure. *Guard:*
  4.3 measures before building on it. *Then:* lock joints for creatures far from the player
  (#126).
- **Two joints lift the arm.** The collarbone and the shoulder both raise it, so a pose is
  ambiguous and the shoulders shrug at idle. *Warning sign:* shoulders that bob while
  walking. *Guard:* the collarbone moves only for what the shoulder's range can't reach.
- **Parts crowd at the top of the chest.** The neck, the collarbones and the upper chest
  overlap and start in contact. *Warning sign:* self-contacts while standing. *Guard:* a test
  that no two parts overlap in the standing pose but neighbours, whose contacts are off.

## Consequences
- Spec 0184's 4.2 settles the parts' sizes, masses, joint limits and how content writes them.
- The gait (Decision 0184-7) drives the toes and the spine; the head's look drives the neck.
- Soft tissue, such as the chest's or the belly's give and movement, stays with #190: it
  shapes and weighs the parts here but adds none.
