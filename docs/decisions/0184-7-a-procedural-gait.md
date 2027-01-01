# Decision 0184-7: Walking is a procedural gait, computed from the body's data

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none

## Decision
1. **The walk is a procedural gait in the intended pose** (owner, 2026-12-31, choice A), made
   by the same stepping the recovery ladder uses (Decision 0184-6), run as a cycle: each foot's
   next placement planned from the capsule's velocity, stride length and cadence from speed,
   the hips rising and swaying over the standing leg, the arms swinging against the legs. A
   few authored key poses give it character.
2. **Every foot placement is planned,** so feet never slide: a turn is a sequence of planted
   steps, never a spin on a planted foot, and stopping is a closing step.
3. **A stagger replaces the next planned placement** rather than starting afresh, so walking
   blends straight into recovering.
4. **The gait is computed from the body's data:** proportions, the parts' masses, joint ranges
   and strengths. Bodies that differ walk differently with no rule of their own: a prosthetic
   or injured leg (less strength, a limited ankle) gives a limp; a heavy load changes the lean.
   Differences are body data, never labels.
5. **Style beyond the body's data,** and recognising someone by their gait, wait for a slice
   that wants them (#189).

## Rationale
One system for walking and recovering, sharing foot placement, keeps feet planted and lets a
walk become a stagger without a seam. Computing the gait from the body makes anatomy matter to
how a body moves, which is what slice 4's anatomy is for.

## Alternatives
| Option | Reason rejected |
|---|---|
| An authored walk cycle, played at speed with the feet pinned | A second system beside stepping; feet slide when speed or direction changes faster than the cycle |
| Motion matching from motion capture | A large captured library, far beyond the MVP |

## Premortem
Six months on, this has failed. Why?
- **It marches.** *Warning sign:* playtesters call it robotic. *Guard:* authored key poses and
  the hips' rise and sway, tuned before 4.3.
- **The walk and the ladder disagree.** *Warning sign:* a hitch when a stagger starts
  mid-stride. *Guard:* point 3.
- **Turning looks wrong.** *Warning sign:* feet scuffing round in place. *Guard:* point 2.
- **Bodies all walk alike.** *Warning sign:* the guard and the character can't be told apart
  by their walk. *Then:* #189's style numbers.

## Consequences
- Spec 0184's 4.2 builds the gait as part of the intended pose.
