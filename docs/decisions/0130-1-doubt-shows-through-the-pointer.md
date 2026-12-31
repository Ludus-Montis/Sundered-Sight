# Decision 0130-1: A surface shows what the character takes it to be; the pointer shows the doubt

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** in part, Decision 0018-1 (untouched stone-like patches marked uncertain
  once the distinction is learned)

> Superseded in part by Decision 0130-3: point 6, the pointer ships in 3b.2 as the probe.
>
> Superseded in part by Decision 0130-7: point 5, the ping no longer says what else a surface
> could be; that waits for a view of what is known (#154).
>
> Superseded in part by Decision 0130-10: points 1 and 3, every surface is drawn as it
> looks; touch tells, never redraws.

## Decision
1. **A surface is drawn in layers.** Its colour is what sight reports. Its surface pattern is
   what the character takes it to feel like: filled in from what they know until they touch
   it, then what they felt. Touching never changes the colour.
2. **The character starts out knowing stone.** They have touched it before, so a wall that
   looks like stone is taken to be stone, and a soft one is a surprise.
3. **After the surprise, the touched patch is drawn as it felt. Every other stone-looking
   patch keeps its stone look.** What is learned is as in Decision 0018-1: those patches are
   now believed to be "stone, or the soft stuff".
4. **A belief says which candidate the character takes a place to be.** The candidates are
   still a set, without probabilities; one of them may be marked as the working guess, and
   that is what the surface shows. How it is picked is settled in 3b.3.
5. **A pointer reads the belief back.** The player aims at a surface and is told what the
   character takes it to be, what else it could be, and how they know (seen or felt), such
   as "stone, by the look of it; could be the soft stuff". It is aimed at the believed world
   the client draws, gathers no evidence, and so works at any distance. Looking closer to
   learn more is a sight ability, for slice 4 or later.
6. **The pointer ships in 3b.3,** as nothing else shows the doubt.

## Rationale
Understanding peels back or adds layers: the character fills in what they expect, and touch
replaces the guess with what was felt. Someone who has handled stone all their life doesn't
stop seeing stone because one patch was soft; they stop counting on it. Keeping colour
apart from the pattern keeps "I can see the difference" for the later skill of telling the
two apart by sight. Aiming at the believed world means the pointer can't leak the truth.

## Alternatives
| Option | Reason rejected |
|---|---|
| Mark every untouched stone-like patch as uncertain (0018-1) | The whole room changes for one touch, though the character still expects stone |
| Recolour the touched patch | Suggests the character can now see the difference |
| Pointer only, surfaces never change | What was felt is lost from the view unless aimed at |
| A message only | Gone in a moment, with no link to the place |
| Aiming gathers evidence | Mixes reading a belief with sensing; needs acuity and distance (slice 4) |

## Premortem
Six months on, this has failed. Why?
- **Players miss that they learned anything beyond the one patch.** *Warning sign:*
  playtesters don't touch a second wall. *Then:* add a faint visual hint of doubt.
- **The pointer becomes the game,** swept over everything instead of looking. *Warning
  sign:* playtesters hold it down constantly. *Then:* shorten what it says; it never says
  more than the character has worked out.
- **The changed pattern reads as the wall itself changing.** *Warning sign:* "did I turn it
  into something?" *Then:* spread the change out from the hand, with the message.
- **Every material needs its own pattern.** *Warning sign:* art work for each concept.
  *Guard:* patterns follow what was felt, not the material.
- **The working guess hides ties** that Decision 0023-2 wants visible. *Warning sign:*
  recognition always picks one. *Guard:* a belief may have no working guess.
- **The working guess becomes a hidden probability,** which Decision 0018-1 rules out.
  *Warning sign:* a rule that ranks or sorts candidates to pick one. *Guard:* the guess
  comes from the evidence, never from ordering the set: say, the candidate the latest
  evidence named, or none.

## Consequences
- 3b.3 gains the pointer, and beliefs that carry their candidates, the working guess and how
  the character knows, for the client to show.
- Patterns come from beliefs, in `view`, never from a sense's palette in `form`: a sense
  reports evidence, and only a belief says what the character takes a surface to be.
- Texture, as a sense reports it, is a feature (Decision 0130-2); the *surface pattern* is
  what a belief draws from it, or from what is expected. Code keeps the two names apart.
- The visual style itself is #129. Whether touch reports texture in 3b.2 is open in
  Decision 0130-2.
