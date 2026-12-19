# Decision 0018-2: Senses are effective abilities that turn truth into evidence

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none

## Decision
An **ability** is something an entity perceives or acts with: touch first, sight in slice
4, later digging, striking and so on. Its **effective** value is what it amounts to right
now, built from the entity's body, skill and conditions. Any entity may attempt an action
within reach; the effective ability decides what comes of it, never whether it may try
(pillar 4).

A sense is a simulation rule: it reads a thing's **true properties** and returns
**evidence** at the resolution the perceiver's effective ability allows. A material has a
true hardness; a coarse touch sorts it into "hard" or "soft", a finer touch into narrower
bands, so two materials a coarse hand confuses feel different to a fine one. Perception
never reads the truth: it receives evidence and updates knowledge and beliefs from it
(Decision 0018-1).

Slice 3 needs only this much:
- one ability, touch, with a **fixed acuity per entity**, set when it is created like
  `Physique`;
- one place that answers "the effective touch of this entity", through which every rule
  asks, so modifiers and growth can arrive behind it;
- one test where two entities of different acuity touch the same patch and receive
  different evidence. The player's character has a coarse touch.

## Rationale
Making touch an ability rather than a hard-coded action lets the same rule serve every
entity, and lets what it reveals depend on who touches. The truth-to-evidence step is the
boundary the handover describes: the simulation produces observations, perception
transforms them with knowledge into what the character understands. Sight in slice 4 has
the same shape (silhouette to detail by acuity, distance and light), so slice 3 builds the
pattern once. A fixed value is the smallest version that still shows effectiveness
changing the evidence.

## Alternatives
| Option | Reason rejected |
|---|---|
| Touch as a fixed action with one result | Every entity would feel the same; nothing for skill or condition to change |
| Base value plus modifiers now | No slice yet has gloves, numbness or injury |
| Growth through practice now | Its own slice (learning to see the difference); needs the fixed version first |
| A general traits registry now | One ability doesn't need ids, levels or a registry; revisit when sight is the second |

## Consequences
- The touch rule lives in `game-sim`, which alone reads materials; evidence leaves it,
  materials don't.
- Materials gain true properties (hardness first) separate from their appearance.
- This is the first piece of the handover's `traits` concept; a registry waits for a second
  ability.
