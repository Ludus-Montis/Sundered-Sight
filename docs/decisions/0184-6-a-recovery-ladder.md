# Decision 0184-6: A body recovers by a ladder of strategies, one balance rule choosing the rung

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (extends Decisions 0157-2 point 4 and 0184-5)

## Decision
1. **Recovery climbs a ladder** (owner, 2026-12-31, choice A), as people's does:
   | Rung | When | What moves |
   |---|---|---|
   | Ankle | balance within the feet, a small push | the ankles lean the body as one piece |
   | Hip | within the feet, a larger push | hips bend; arms and head swing against it |
   | Step | out of the feet's support, within a step's reach | a foot placed where the balance is heading |
   | Hop | out of a step's reach, or the stepping leg blocked or crossing | the standing leg hops, the free leg and arms out as counterweights; perhaps several |
   | Brace | beyond all of those | arms reach to take the fall, the head tucks |
2. **One balance rule chooses the rung** (Decisions 0157-2, 0184-5): how far the balance is
   heading outside the support, against what each rung can reach. A rung that fails leaves the
   balance still out, and the next check climbs to the next rung. A hurt leg, a blocked foot or
   a heavy load changes which rung is reached with no rule of its own.
3. **A chosen rung runs to its end** before the rule chooses again, as a step does, so a
   borderline hit can't flicker between rungs.
4. **The ankle and hip rungs happen while carried** (Decision 0184-5): a light hit is absorbed
   visibly, without handing the hips to physics.
5. **Counter-movements scale** with how far the balance is out: small hits, small adjustments.
6. **Each rung is an intended-pose behaviour;** the motors carry it out. How fast and long a
   step or hop is follows from how urgent the recovery is.
7. **Two plain-data seams, so a learned controller could take over later** (owner; #188):
   the chooser, from a view of the balance to a rung and its numbers, and the intended pose.
   A policy at the first decides between the authored rungs; at the second it replaces them.
   Nothing is built for it now.
8. **Order of building:** ankle, hip and step in 4.3; hop and brace as their own steps after
   them, or later than the MVP if they don't fit. A fall is still correct where a rung is
   missing, only less graceful.

## Rationale
Going straight to a step made every hit a stagger in the mocks. People's own order of
strategies, chosen by one rule, makes light hits quiet and big ones dramatic, and keeps
Decision 0157-2's one balance. Hopping is what a body does when knocked hard sideways and left
on one leg. The seams cost nothing extra, since the chooser and the intended pose exist anyway.

## Alternatives
| Option | Reason rejected |
|---|---|
| A learned controller now | A training pipeline, opaque behaviour, and determinism resting on its weights; kept open by the seams (#188) |
| Authored reactions per kind of hit | Sorts hits into kinds instead of judging balance, against Decision 0157-2's one balance |

## Premortem
Six months on, this has failed. Why?
- **Rungs flicker.** *Warning sign:* twitching between leaning and stepping on a borderline
  hit. *Guard:* point 3.
- **Hopping never works.** *Warning sign:* every one-leg recovery falls. *Guard:* point 8.
- **Arms and head flail.** *Warning sign:* counter-swings look like panic on small hits.
  *Guard:* point 5.
- **Too much for 4.3.** *Warning sign:* 4.3 grows past what one PR can be reviewed in.
  *Guard:* point 8's order.
- **The seams don't fit a policy after all.** *Warning sign:* #188's first trial needs state
  the chooser's view doesn't carry. *Then:* the view is plain data, and can gain fields.

## Consequences
- Spec 0184's 4.3 builds the ladder's first three rungs and their tests; hop and brace follow.
