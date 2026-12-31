# Decision 0157-2: A hybrid body: carried hips, powered limbs, one balance

- **Status:** accepted
- **Date:** 2026-12-30
- **Supersedes:** none (takes up #51, #53, #88 and #89 in part)

## Decision
1. **The body is a hybrid** (owner, 2026-12-30). A capsule carries the hips, so walking and
   jumping stay responsive. Every other part is a physical body on a powered joint.
2. **Limbs interact individually** (owner). A wall, a blade or another limb can stop or deflect
   one, and hits land on parts and joints.
3. **The intended pose and the actual pose are separate from the start.** Anatomy and movement
   set the intended one; physics gives the actual one, which decides hits and is what senses
   read. Until 4.3 the two are equal.
4. **One balance decides stability.** Any impulse, on any part, pushes it: a blow, a shove, a
   bad landing. A body falls when it can't get a foot under itself, not at a damage number.
5. **A body is steady, staggered, down or getting up.** Past its stability it goes limp and
   ragdolls (owner). The simulation chooses where a recovering foot should go, and the
   powered leg has to get there.
6. **All of it is the simulation's truth,** deterministic and headless; the client draws what is
   perceived of it (#53).

## Wants
From the owner, for slice 4's spec to turn into acceptance criteria. They hold for the player
and for creatures alike.
1. An unhurt biped that stands, walks, turns, stops or takes a step up or down doesn't look
   unstable, and never staggers by itself.
2. A hit to the leg can make it stumble; a light enough one doesn't.
3. A staggered body tries to regain its balance with its limbs. It recovers if it can place a
   foot in time, and falls if it can't, or if something stops the foot.
4. A hit to the arm can make that hand drop what it holds, which falls as its own object and
   can be picked up again.
5. An impulse beyond the body's stability ragdolls it, and it can get up.
6. The same hits give the same result.

## What the trial showed
A throwaway trial (2026-12-30, outside the repo) ran this shape in Rapier 0.36, and the owner
called it "a good first look". A figure of 80 kg absorbed a 25 N·s shove to the chest,
caught itself with one step at 45 and 60, and went down at 80 from the front. A 20 N·s hit to
the shin made it stumble, and 25 N·s to the sword arm disarmed it. These numbers are first
guesses, not requirements.

On cost, a separate timing of figures of 14 parts and a sword, fighting in pairs on a flat
floor on one cloud machine, took per 30 Hz tick (33 ms):

| Figures | Mean | Worst |
|---|---|---|
| 2 | 0.3 ms | 0.7 ms |
| 10 | 2.0 ms | 3.0 ms |
| 20 | 3.1 ms | 5.9 ms |
| 50 | 7.6 ms | 10.9 ms |

Repeated runs matched exactly on that machine. The game's terrain, the owner's machine and
matching across platforms are untested.

**To refine, in this order,** by what the MVP's fight needs first:
1. Impulses from real contact, a swung blade meeting a part, in place of scripted pushes.
2. Balance on the dungeon's ground: steps, the trench's edge, a wall at the back.
3. Staggers that are short and that the player can steer.
4. Grip and a leg giving way from the strength of the part, in place of fixed thresholds.
5. Getting up under its own power; the trial's is guided and looks lifted.
6. Polish of the gait and poses.

## Rationale
Limbs that only play an animation can't be stopped by a wall or knocked aside. A body balanced
purely by physics can, but is hard to tune and stumbles when the player only wanted to step
left. Carrying the hips keeps control where the player feels it and leaves the limbs free. One
balance gives stumbles, knockdowns and bad landings the same rule, and makes a hurt leg or an
obstacle matter without a rule of its own.

## Alternatives
| Option | Reason rejected |
|---|---|
| Limbs posed around the capsule, no physics | Limbs can't push, be stopped or be knocked aside |
| A full active ragdoll, balance and walking by physics alone | Affordable, but hard to control and tune |
| Ragdoll only on death | No stumbles, drops or recovery |

## Premortem
Six months on, this has failed. Why?
- **Fights feel floaty, with weak limbs flailing.** *Warning sign:* well-aimed swings miss.
  *Guard:* tune one swing against a post (4.4) first. *Then:* stiffen the joints until the
  limbs all but follow the intended pose.
- **Being staggered is frustrating.** *Warning sign:* fights lost while waiting for control.
  *Guard:* short staggers, a steerable step, and no staggering someone for ever.
- **The physics engine fights determinism or the boundary.** *Warning sign:* the same inputs
  giving different positions, or rules in the engine's callbacks. *Guard:* slice 4's spec
  settles the boundary first, with a determinism test on every platform released.
- **Terrain is too costly as collision shapes.** *Warning sign:* tick times far above the
  trial's. *Guard:* 4.3 measures against the dungeon before anything is built on it.
- **Hips and limbs disagree.** *Warning sign:* the body slides on while a foot is stuck, or the
  hips go through what stops the limbs. *Guard:* contacts on limbs feed back to the capsule.

## Consequences
- Slice 4's spec settles the engine's boundary, terrain as collision shapes, and what the
  capsule, the pose, the contacts and the client's updates look like where 4.1 and 4.2 meet.
- `Contacts` stays as it is until 4.3 gives contacts per part (#141).
- The first dependency on a physics engine comes with 4.3.
