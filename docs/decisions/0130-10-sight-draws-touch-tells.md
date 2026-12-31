# Decision 0130-10: Sight draws; touch tells

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-1 points 1 and 3 (a surface's pattern is what the
  character takes it to feel like, a touched patch drawn as it felt); Decision 0130-7 point 1
  ("feels like" where touch says so); Decision 0130-9 points 1 and 4 (a look's guess becomes
  what it was felt as, and is drawn so; `Guess::elsewhere`); spec 0130 3b.3c settled points 1
  and 3 (`Reading.substance`, refreshed in place)

> Superseded in part by Decision 0130-11: points 3 and 4, a later sense is told only when it
> differs; `Reading.found` replaces `felt`.
>
> Superseded in part by Decision 0169-2: point 2, a new patch is judged against its own
> sense's finding, kept until bettered.

## Decision
1. **Every surface is drawn as it looks** (owner, 2026-12-31, after playing 3b.3c): its colour
   and its pattern are what sight made out. A touch never redraws anything. The chalk is told
   from stone by its own look (Decision 0130-8), as before any touch.
2. **A look's guess stays what sight takes it to be;** what touch found on it is told beside
   it (owner, choice W1): the kind the last patch on that look was taken to be, wherever the
   look is seen. A new patch is still judged against what the look was last felt as, else
   sight's guess (Decision 0130-9 point 2), so touching the chalk again surprises nothing.
3. **The ping says what is seen, then on a line of its own what was felt** (owner):
   ```
   looks like white stone
   felt soft and smooth
   ```
   What was felt is worded like the guess: a named kind by its name ("felt like stone"), an
   unnamed one by what set it apart ("felt soft and smooth"). A patch reads the same way: its
   look's guess, then what was felt there. Nothing felt, no second line.
4. **`Reading` carries `guess` and `felt`,** each an `Option<KnownKind>`: what sight takes it
   to be, and what touch found on it. `Guess` and `Reading.substance` go: the frontend draws
   from the look alone.

## Rationale
In play, the whole white stone redrawing at a touch read as the world changing, not as the
character learning. The slice's lesson (Decision 0130-8 point 1) is that sight makes out what
it can and touch tells the rest: the eyes' picture stays, and what was learned is told. Drawing
from the look alone also needs nothing redrawn, so the client's refresh-in-place machinery and
its cost go.

## Alternatives
| Choice | Option | Reason rejected |
|---|---|---|
| Drawing | A touched patch drawn as felt, the rest as seen | Still the world changing at a touch, if only locally |
| Drawing | The whole look drawn as last felt (as built) | Not sold on it in play (owner) |
| Ping | What was felt only where it was felt | Untouched chalk says nothing of what is known of its look |
| Ping | "felt like soft, smooth rock" | Longer; the owner's wording describes |

## Premortem
Six months on, this has failed. Why?
- **Touching feels like it did nothing:** no visible response. *Warning sign:* playtesters
  ping again and again to see if anything happened. *Then:* a local mark where touched, or the
  stood-out cue made stronger.
- **What is known can never show in the drawing,** when a later step wants it to (a learned
  look, magic swapping a substance). *Warning sign:* a step needs knowledge drawn. *Then:* one
  drawn value per look, sent by perception.
- **"Felt" reads oddly on a face never touched.** *Warning sign:* "I never touched that".
  *Then:* reword it ("felt soft elsewhere"), or tell it only where touched.
- **Two materials share a look,** so a far face claims a feel it doesn't have (as Decision
  0130-9's premortem). *Warning sign:* content gives two materials one appearance. *Then:*
  give each its own look.
- **The ping grows long** as properties join (powdery and so on). *Warning sign:* lines wrap.
  *Then:* #153's wording review.

## Consequences
- `view`: `Reading { broader, guess, felt, others, features }`; `Guess` goes.
- `perception`: a look holds the kind it was last felt as; readings build `guess` and `felt`.
- `bevy-client`: each face's pattern values come from its look when its region is meshed;
  `Touched`, the refresh in place and the quads' centres go; `Known` keeps patches and looks
  for the ping, which words two lines.
