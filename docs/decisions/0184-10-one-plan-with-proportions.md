# Decision 0184-10: One body plan, with each body's proportions

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** none (settles how content writes 4.2's parts, spec 0184)

## Decision
1. **A body plan holds the structure** (owner, 2027-01-01, choice C): the 22 parts and their
   joints (Decision 0184-9), each joint's limits, and each part's default share of the
   body's height and mass, from a human measurement table. It is content, one for the biped
   (other plans, #186).
2. **A body gives its height and mass, and named sliders,** each a multiplier on the plan's
   defaults. Its frame: shoulder width, hip width, waist width and height, leg length, knee
   height (the thigh against the shin), arm length and chest depth. Its flesh, on the surface
   elements (Decision 0184-12): the chest's size, spread, height and projection; the belly's
   size and height; the seat's size, width and projection; the upper back; and muscle and fat
   for the arms and for the legs, with the muscle's quality (Decision 0184-13). The parts' sizes and masses follow from them. Finer shaping
   that changes no volume to speak of (nipples, dimples, folds, smoothing, style) is the drawn
   rig's, within the physical surface's tolerance (point 5).
3. **Each proportion has a range,** and content refuses a body outside it. The plan's defaults
   (de Leva's table, spec 0184 4.2 point 12) are the realistic body, every slider at 1; a
   range may reach well past human for fantasy bodies (owner, 2027-01-01), while human
   presets keep to the realistic band. The parts' masses are re-normalised to the body's
   mass, so they always sum to it.
4. **Presets are content, never rules.** A male and a female default are two sets of these
   numbers; nothing in the simulation reads a sex or a preset's name (Decision 0184-7 point
   4: differences are body data, never labels).
5. **The plan is the physical skeleton only.** A drawn rig over it, with many more bones
   (fingers, twist bones, soft tissue), is the client's, driven from the parts' pose (#53,
   #190). Big game skeletons of some 100 bones are such rigs sitting over a few physical
   bodies.

## Rationale
A slider per proportion keeps bodies consistent by construction and cheap to write, and
still lets bodies differ enough to walk and balance differently. Keeping the visual rig
apart from the physical skeleton keeps the simulation small and lets the look grow without
touching the rules.

## Alternatives
| Option | Reason rejected |
|---|---|
| A: every part authored per body | 88 numbers or more per creature, easily inconsistent; no presets |
| B: one plan, scaled by height and mass alone | Every body the same shape; no broad shoulders or wide hips |

## Premortem
Six months on, this has failed. Why?
- **A wanted body can't be made.** *Warning sign:* asked for one part to differ, a long neck
  or a prosthetic shin. *Then:* a per-part override on top of the proportions.
- **Sliders make impossible bodies.** *Warning sign:* joints or the gait break at the
  extremes. *Guard:* point 3's ranges.
- **Mass stops adding up.** *Warning sign:* the parts don't sum to the body's mass. *Guard:*
  point 3's re-normalising, with a test.
- **Presets harden into a switch in the rules.** *Warning sign:* code branching on sex.
  *Guard:* point 4.

## Consequences
- The character in `room.json5` gives height, mass and proportions in place of its radius;
  its capsule follows from the parts (#57, Decision 0184-1).
- The measurement table and the proportions' ranges are settled with the parts' content.
