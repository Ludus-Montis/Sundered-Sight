# Decision 0184-12: Surface elements give the physical body its outer shape

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** none (adds to Decisions 0184-9 and 0184-10)

## Decision
1. **The physical body is layered from the inside out** (owner, 2027-01-01): each part's core
   shape, a tapered rounded shape or a box, sized from the proportions; surface elements
   fixed on parts; worn layers later (#222); the client's drawn rig over all of it.
2. **Eighteen surface elements, of ten kinds** (owner, choice B: limb elements now, and
   flesh on both sides of every joint that bends far), each fixed to one part:
   - chest, left and right, on the upper chest (pectorals or breasts: one element, sized);
   - upper back, on the upper chest (the trapezius: what the head meets tilted back);
   - belly, on the abdomen;
   - seat, left and right, on the pelvis;
   - shoulder, left and right, on the upper arm (the deltoid);
   - upper arm, left and right, on the upper arm in front (the biceps);
   - forearm, left and right, on the forearm in front (its flexors);
   - thigh front, left and right, on the thigh (the quadriceps);
   - thigh back, left and right, on the thigh (the hamstrings and inner thigh);
   - calf, left and right, on the shin.
   What meets at each joint: elbow, biceps and forearm; hip bending, thigh front and belly;
   hip stretching back, seat and thigh back; legs together, one thigh back and the other;
   knee, calf and thigh back; arm across the body, biceps and chest; neck bent, the head and
   the upper chest, which are not neighbours; neck tilted back, the head and the upper back.
   The wrist, ankle, toes and spine are limited by their joints alone. A test checks that at
   every joint's limit either flesh meets or the limit alone is meant to decide.
3. **Each is sized by sliders with ranges,** beside Decision 0184-10's (its point 2 lists
   them all): the chest's size, spread, height and projection; the belly's size and height;
   the seat's size, width and projection; the upper back; and muscle and fat for the arms
   and for the legs, shared out over their elements. Muscle and fat both add size and mass;
   only muscle adds strength, and fat is what will give (#190). Near zero, an element all but
   vanishes.
4. **In 4.2 an element is rigid:** it moves with its part, collides, and adds its mass to its
   part, moving the part's centre of mass. It has no joint, so the body stays 22 parts on 21
   joints. Later an element can become soft, a small body on a spring that gives and moves
   (#190).
5. **Elements collide with everything but their own part,** neighbours' elements included;
   only neighbouring core shapes, which meet at their joint, ignore each other. So a joint's
   range for a body is the least of its limit and where its flesh meets: a knee bends only
   until calf meets thigh, a more muscular body crouches less deeply, and nothing passes
   through (owner: no calf and thigh clipping in a crouch). The intended pose honours it, not
   only 4.3's physics.
6. **The drawn rig fits the physical body by construction.** The client is told the parts'
   and elements' sizes once and their pose each tick; its bones follow parts and elements one
   to one, and its surface stays within a tolerance of the physical one, checked in a set of
   poses (standing, mid-stride, crouched). Creases at the joints are the client's to draw
   within it.

## Rationale
The owner wants the drawn and physical bodies tied closely, so what is seen touching is what
touches, and no part of a body passes through another. Named elements put the flesh where
it sticks out from the bone, let a body's shape change its balance, and give #190 exactly the
pieces to make soft. Letting flesh limit a joint is how a real knee stops.

## Alternatives
| Option | Reason rejected |
|---|---|
| Five trunk elements, limbs by tapered core shapes alone | Recommended; the owner wanted the limbs' flesh as elements now, for the crouch and #190 |
| Core shapes moulded to fit, no elements | Nothing to make soft later; #190 would split the parts first |
| Soft elements now | Needs the physics engine, which comes in 4.3 |

## Premortem
Six months on, this has failed. Why?
- **Flesh limits are found by search each tick and cost too much.** *Warning sign:* the pose
  taking longer than its measure (Decision 0184-11). *Guard:* each body's flesh limits are
  worked out once, when its proportions are set, as a reduced range per joint.
- **Elements crowd the swing.** Chest and shoulder elements meet the upper arm mid-stride.
  *Warning sign:* self-contacts while walking. *Guard:* the overlap test through a stride
  includes elements; the arm swing clears them, as it clears the hips.
- **A flesh limit stops a wanted pose.** A heavy body can't crouch enough to charge a jump.
  *Warning sign:* a body whose crouch can't reach its charge's depth. *Then:* #190's soft
  elements compress, or the crouch widens the knees.
- **Drawn and physical drift apart.** *Warning sign:* the tolerance test failing. *Then:* an
  element kind added in content.
- **Fixed elements feel hard.** A chest against a wall stops dead, like bone. *Warning sign:*
  4.3's contacts looking wrong. *Then:* #190.
- **Too many sliders:** some 24. *Warning sign:* bodies hard to author.
  *Guard:* presets as starting points.

## Consequences
- The character's content gives these proportions; the spec's API section lists them.
- What the client is told includes the body's shape once and its pose each tick.
- Worn layers (#222), and bones, organs and joints as targets (#223), build on these layers.
