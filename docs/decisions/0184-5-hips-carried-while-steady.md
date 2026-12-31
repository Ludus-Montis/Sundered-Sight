# Decision 0184-5: The hips are carried while steady, and held by balance state once disturbed

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0157-2 point 1: the capsule carries the hips while the body is
  steady, rather than always

## Decision
1. **Steady and undisturbed, the hips are carried exactly** by the capsule (owner, 2026-12-31,
   choice E): kinematic, upright, over the planted feet. The limbs stay physical, so a wall or
   a blade can still stop one. An unhurt body at rest neither trembles nor slides (want 1).
2. **A disturbance hands the hips to physics:** a hit, a shove, a bad landing, or a contact on
   the hips or a limb that the carried pose would push through. The switch keeps the hips'
   velocity, so the whole body takes the blow.
3. **Once physical, a hold whose strength follows the balance state** (Decision 0157-2 point
   5): firm while shaken, weak while staggered so the feet must catch it, none once down, and
   ramping back while getting up. It holds the hips upright, at standing height, and over the
   middle of the feet side to side; it never pulls them along the line of a push. Balance
   comes back by stepping.
4. **Calm again, the body is carried once more,** blended from where physics left the hips
   over about 0.4 s.
5. **Steps are real steps:** the swing foot follows a path that lifts, swings and plants, the
   leg's pose solved from it in the intended pose; where the foot goes comes from where the
   balance is heading (capture point, after SIMBICON's foot placement). No foot is anchored:
   a planted foot holds by friction and the weight on it, and a foot stopped by a kerb, a step
   or the other leg makes the step fail, so the body stumbles or falls (want 3; a trip as in
   Exanima).
6. **Joints have ranges of motion,** as anatomy data (4.2): hips, shoulders, waist and neck as
   limited ball joints, knees and elbows as hinges, ankles on two axes, each motor firm,
   damped, and capped at the joint's strength, so a limb holds its pose until something
   stronger moves it.
7. **Getting up follows authored poses,** chosen by how the body lies (face up: sit up, draw
   the feet under, stand; face down: hands and knees, plant a foot, stand), tracked by the
   motors with the hold helping.

## Learned in the mocks
Mocks on the spike branch `chore/spike-physics-determinism`, `spikes/hips-mock/` (throwaway,
never merged): `index.html` (options A to D in 2D), `c-refined-3d.html`, `e-3d.html`.
- **A** (carried always) never trembles, but its steps and falls are scripted. **B** (one hold
  strength) never gives. **D** (no hold) can't stay up. **C** (hold by balance state) shows
  "standing until it can't", but trembles at rest and slides; E keeps C's physics and A's rest.
- A light foot on an ankle motor stiff enough to stand on oscillates at a 60 Hz step; Rapier's
  acceleration-based motors are too weak to bear the body's weight; force-based ones are used.
- An upright spring stiff enough for the hips' lean overshoots and stalls about twist and roll,
  where the hips alone have little inertia: gains are per axis, or the engine's damping does it.
- Legs solved from where the hips *are* let the body wander; solved from where the hips should
  be, they push it back over the feet.
- Legs aimed along the world's axes, not the hips' facing, make a slight turn feed itself.
- Feet left far apart by a recovery need a settling step, or the body slides out of the stance.
- E's carried phase measured 0.0 mm of jitter and of foot slide at rest. Its physical phase,
  with ranges of motion, lifted steps and no anchors, was not yet stable: it fell or wandered
  after most hits. That is 4.3's work, against its tests.

## Rationale
Carrying the hips at rest meets want 1 by construction and keeps control where the player
feels it; physics only when something happens keeps every hit, stumble, trip and fall
physical. This is the blend active-ragdoll tools use (pinned to the animation until hit,
handed to physics, blended back), with SIMBICON's foot placement for recovering.

## Alternatives
| Option | Reason rejected |
|---|---|
| A: hips always carried | Steps and falls scripted; the hips can't give |
| B: one hold strength | Never gives way |
| C: physical always, hold by balance state | Trembles at rest and slides |
| D: no hold | Can't stay up without a full balance controller |

## Premortem
Six months on, this has failed. Why?
- **A visible pop at the switch.** *Warning sign:* the body jerks when a hit lands, or as it
  settles back. *Guard:* the switch keeps velocity; the blend back takes about 0.4 s.
- **The physical phase never feels right.** *Warning sign:* light hits that should be absorbed
  make it fall or wander, as in the mock. *Guard:* 4.3's first acceptance tests are wants 1 to
  3 in the physical phase, measured, before anything is built on it.
- **The switch feels arbitrary.** *Warning sign:* the same light hit sometimes gives and
  sometimes doesn't. *Guard:* the switch is any impulse or blocking contact, and what follows
  is the one balance rule, not a threshold of its own.
- **Carried hips pass through things.** *Warning sign:* hips into a wall while steady.
  *Guard:* such a contact is a disturbance (point 2).

## Consequences
- Spec 0184 lists this under Settled; 4.2 gives joints their ranges and the intended pose its
  steps; 4.3 builds the physical phase and its tests.
