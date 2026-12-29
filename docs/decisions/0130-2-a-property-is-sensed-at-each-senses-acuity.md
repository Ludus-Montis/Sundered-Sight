# Decision 0130-2: A property is sensed by each sense that can reach it, from its own source, at its own acuity

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** in part, Decision 0094-1 point 3 (sight never reports hardness; seen and
  felt texture as two kinds)

## Decision
1. **A property has one true value; a sense reports it only at its acuity** (owner,
   2026-12-29). The value is the property's most representative one, such as hardness on
   its 0 to 10 scale (Decision 0094-3). A sense makes out a band of it as wide as its acuity
   allows (Decision 0018-2): sight wide bands or a binary (hard or soft), touch narrower
   ones that tell similar materials apart, and a measuring tool, later, the number itself.
2. **One property kind may be reported by several senses, each from the source it can
   reach.** Sight reads only the appearance; touch, and a tool, read the material. So
   hardness *as it looks* is an authored value on the appearance, beside colour, and
   hardness *as it feels* is the material's true hardness. Chalk shares rock's appearance,
   so it looks hard and feels soft: the eyes can be wrong, not just vague.
3. **Hardness is confirmed only by touch.** What sight reports is evidence like any other,
   and the belief weighs the two (3b.3).
4. **Texture is one feature kind**, whichever sense made it out: sight reports rough and
   sharp from the appearance, touch rough and blunt from the material. The observation
   already carries which sense gathered it, so a feature's name never says "seen" or
   "felt".
5. **Nothing is built for it now.** In 3b.1 sight reports colour only. Sight's hardness, and
   texture from either sense, arrive when a rule or the pointer reads them (Decision 0094-1
   point 2). Temperature and weight are later property kinds, reported by touch (weight
   needs lifting, an action), and wait for a slice that needs them.

## Rationale
"Something can look hard at first glance" (owner): sight does make out hardness, roughly,
and can be fooled. Reading it from the appearance keeps every sense to what it can reach,
which is what makes the lookalike work; reading it from the material would make sight vague
but never wrong, and chalk would look soft. One feature kind per property, with acuity per
sense, keeps a sense's resolution in one place and lets a tool arrive as the finest
instrument rather than a new kind of evidence.

## Alternatives
| Option | Reason rejected |
|---|---|
| Hardness touch-only; "looks hard" is only what the character expects | Sight does give a first impression of hardness, and an unfamiliar material would give none |
| Sight bands the material's true hardness | Never wrong, only vague: chalk looks soft and slice 3's surprise is gone |
| Seen and touched texture as two feature kinds | The same property twice; the sense is already on the observation |

## Premortem
Six months on, this has failed. Why?
- **Apparent values drift from true ones by accident.** An author tunes a material's
  hardness and forgets its appearance. *Warning sign:* a material that looks harder or
  softer than it is, which nobody meant as a lookalike. *Guard:* a content check (#139)
  lists each appearance whose "looks hard" band disagrees with one of its materials, so
  every disagreement is seen as deliberate or a mistake.
- **Every visual cue becomes an "apparent X",** and appearances bloat. *Warning sign:*
  appearances with more fields than materials. *Guard:* an apparent property waits until a
  rule reads it, as any property kind does.
- **Sight and touch compete in the belief.** *Warning sign:* a belief that flips with each
  look. *Guard:* evidence gathered more directly outranks evidence gathered less so: touch
  outranks sight. That rule is settled in 3b.3 with the working guess (Decision 0130-1).

## Consequences
- The pointer's "how they know" (Decision 0130-1) is the sense on the observation, not a
  part of the feature.
- Open, for the start of 3b.2: whether touch reports texture as well as hardness, or "soft"
  is drawn with one stand-in surface pattern.
