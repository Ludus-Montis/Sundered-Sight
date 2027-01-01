# Decision 0184-11: The pose is a whole-body solve, started each tick from an exact one

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** none (settles how 4.2 makes the intended pose, spec 0184)

## Decision
1. **One seam: targets in, pose out** (owner, 2027-01-01). The gait and the look say where
   the feet, the hips, the head and, from 4.4, the hands should be; a solver gives every
   joint's angle. Nothing that calls it knows which solver answered.
2. **An exact start each tick** (B): the hips from the capsule with the gait's rise and sway;
   each leg by a closed-form two-joint solve to its planned foot, the knee bending towards the
   facing, the ankle meeting the ground and the toes bending as the heel lifts; the spine and
   neck sharing out the lean and the look, each joint within its limits; the arms swinging
   against the legs clear of the hips; key poses on top. Its targets stay within 98% of a
   leg's reach, so a straight knee never snaps.
3. **A whole-body refinement on that start** (C, owner's choice): a fixed number of rounds
   towards weighted goals: the centre of mass over the feet, the hands, the look, and near
   the start. Planted feet on their planned spots and joint limits are hard bounds, never
   goals. It starts from this tick's exact pose, never last tick's, so the pose depends only
   on this tick's inputs.
4. **The refinement can be turned off per body,** leaving the exact start: for creatures far
   from the player if posing costs too much, and to test the exact start alone.
5. **The weights and the number of rounds are content,** each goal with a test.

## Rationale
The owner wanted the whole-body solve for what it couples: balance, reach and lean together,
and other body plans as other goals rather than code per limb. Starting it from the exact
solve each tick removes its two worst sources of flicker, history and rounds that don't
converge, keeps the feet where the gait planned them, and makes the exact solve the fallback
for free, since it is the refinement's start and not a spare.

## Alternatives
| Option | Reason rejected |
|---|---|
| A: key poses blended by speed and phase | Feet slide; against Decision 0184-7 point 2 |
| B alone: the exact solve | Recommended first; the owner preferred the whole-body coupling now, with B as its start and fallback |
| C from last tick's pose | The pose depends on history; rounds that don't converge let the feet lag in a fast turn |

## Premortem
Six months on, this has failed. Why?
- **The refinement undoes the feet.** *Warning sign:* feet creeping while standing or
  turning. *Guard:* planted feet are hard bounds (point 3).
- **Near-equal answers flicker.** *Warning sign:* an elbow or knee hopping between two poses.
  *Guard:* a strong pull towards the exact start, and a test that the pose changes smoothly
  through a stride.
- **The weights tangle.** *Warning sign:* a fix to the lean spoils the walk. *Guard:* few
  goals, weights in content, a test per goal.
- **It costs more than estimated** (20 to 50 µs a body, unmeasured). *Warning sign:* posing
  50 bodies past some 2 ms a tick. *Guard:* measured in 4.2. *Then:* point 4.
- **Tests go soft** within tolerances. *Warning sign:* mutants surviving in the solver.
  *Guard:* the exact start's tests are exact, and the refinement's are checked against it.

## Consequences
- Spec 0184's 4.2 gives the seam's types, the goals and the measure of its cost.
- 4.3's recovery steps and 4.4's grip are new targets through the same seam.
