# Decision 0023-1: Sight makes out elements by apparent size, against acuity and light

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none (the sight sense of Decisions 0018-2 and 0021-1)

## Decision
1. **What is made out.** A thing seen is a set of **elements**: its silhouette, and finer
   traits (fur, breathing, the grain of a wall). An element is made out when its
   **apparent size** (its size divided by its distance) is at least what the observer can
   resolve. What they can resolve comes from their effective sight acuity, made worse by
   poor light. There is no sight-range constant: distance, light and acuity meet in one
   comparison, and bigger things are made out further off.
2. **The silhouette is one element**, made out whole: a body reads as four-legged or
   upright before any of its traits. Traits are finer and drop off first. Content may
   write an element's size relative to its holder in powers of two (a head is −2 relative
   to its body).
3. **Size is always made out** for anything seen at all. With nothing else made out, the
   thing is just "something".
4. **Detail is limited, never faded.** Less made out means fewer features in the
   observation (Decision 0021-1), never a fainter or blurred picture.
5. **Detail can be graded.** A feature's value is banded (Decision 0021-1), so a trait can
   be made out coarsely before finely ("fur", then "coarse grey fur"). Slice 4 starts with
   made out or not, and adds bands where needed.
6. **Light.** Slice 4 has the room's ambient light and a torch the character carries,
   whose light falls off with distance. Where there is no light, nothing is made out by
   sight. Shadows and blocked views come later.

## Rationale
The idea comes from Abhelm's perception design (its Decisions 0342-6 to 0342-8): detail
limited by distance rather than drawn faintly, the silhouette as one element, traits finer.
Abhelm set distinctness from a linear sight range, which suited tiles. In a continuous 3D
world, apparent size against resolving power is how sight works: it needs no range
constant, and acuity and light fit as factors rather than new cases. Slice 4 is "something
in the dark", so light can't wait.

## Alternatives
| Option | Reason rejected |
|---|---|
| Abhelm's `1 − distance ÷ sight range` with scale classes | A range constant and a straight line; apparent size does the same job without them in continuous space |
| Fading or blurring by distance | Shows the wrong cause, and the owner rejected it in Abhelm |
| Distance only, light later | Slice 4 is about the dark |
| Each part of the silhouette dropping off separately | "At range it is just a torso": the silhouette reads as a whole |

## Consequences
- The sight sense needs each element's size, its distance, the light at the thing, and
  the observer's acuity.
- Light becomes simulation truth: an ambient level and point lights with a falloff.
- Content gives each creature and ground its elements and sizes.
