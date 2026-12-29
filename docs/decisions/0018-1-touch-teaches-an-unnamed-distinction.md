# Decision 0018-1: Touch teaches a belief about the place and an unnamed distinction

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none

> Superseded in part by Decision 0130-1: untouched stone-like patches keep their stone look, and a pointer shows the doubt.
> Superseded in part by Decision 0130-3: touch comes from collision, so walking into a wall feels it; touching on purpose waits for #140.

## Decision
Slice 3 (the stone that's soft) keeps four things apart:
- **truth:** what a patch is made of, a material only the simulation reads;
- **appearance:** what a sense reports of it. Sight reports "grey, rough stone" for both
  rock and the soft material; touch reports how hard it feels;
- **knowledge:** concepts the character holds that link appearances to kinds. At the start,
  "stone looks grey and rough and feels hard";
- **beliefs:** what the character takes particular places to be.

When a touch contradicts what the character expected, it learns two things:
1. **A belief about that place:** this patch is soft.
2. **An unnamed distinction:** some things that look like stone are not. Knowledge gains a
   concept with no name ("soft, grey-looking"), and from then on every untouched patch
   that looks like stone is believed to be "stone, or the soft stuff".

Beliefs are **sets of candidates**, not probabilities. Touch can't teach a name; a name
comes later through study, teaching or written records, attached to the same concept.

The rest of slice 3:
- Touching is a deliberate action at a surface within arm's reach; the soft patches are in
  walls, so walking alone reveals nothing.
- The character sees the whole room: no sight radius or blocked views until slice 4.
- Beliefs live in the character's own memory, at its own resolution (for example per
  square metre of surface), never in terrain grid cells.
- The frontend receives appearances and beliefs, never a `Material`: untouched stone-like
  patches look alike, the touched one is marked soft, and the rest are marked uncertain
  once the distinction is learned.

## Rationale
A belief about one place only would note a fact without learning anything. The distinction
shows the premise in one interaction: what the character learned changes how the whole
room looks to them (pillars 1, 2 and 5), while the truth stays the same. It also creates
the concept that a name (learning by study) and a visual cue (learning to see the
difference) can later attach to. Candidate sets are exact, testable and easy to show;
probabilities wait until a slice needs degrees of confidence.

## Alternatives
| Option | Reason rejected |
|---|---|
| A belief about the touched place only | Nothing is learned; it's a map marker |
| Learning the name by touch | Touch can't tell you a name; naming belongs to study and teaching |
| Learning to tell them apart by sight now | Needs abilities that grow with practice; a later slice built on this one |
| Probabilistic beliefs | Harder to test and to show; no slice needs degrees yet |
| Feeling the floor underfoot | Walking around would reveal everything without a choice; a later addition |

## Consequences
- Slice 3's spec covers knowledge (concepts), beliefs (candidate sets per remembered
  place) and their update from touch evidence.
- Terrain gains a soft material that looks like rock; its name is still the owner's call.
- The contract test for the `api` split checks that no `Material` reaches the frontend.
