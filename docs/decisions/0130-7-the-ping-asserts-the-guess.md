# Decision 0130-7: The ping asserts the guess, and leaves the doubt to a view

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-1 point 5 (the pointer tells "what else it could
  be"); spec 0130 3b.3b settled point 11's "could be"

> Superseded in part by Decision 0130-10: point 1, the ping says what is seen, then on a line
> of its own what was felt.
>
> Superseded in part by Decision 0130-12: points 1 and 2, a guess no later sense disputes is
> named without "looks like".

## Decision
1. **The ping says what the character takes a surface to be, and only that** (owner,
   2026-12-31): no "could be", no contradiction between senses. "Looks like" where the guess
   is by sight or by what was felt nearby, "feels like" where touch says so here.
2. **A named kind is named:** "looks like stone".
3. **An unnamed kind under a named broader kind is worded by it,** with what set it apart:
   "feels like soft, smooth rock". The chalk's kind sits beside stone under rock, so it is
   rock, not stone, that it is worded by.
4. **With no kind to group it under, the ping describes:** an unnamed kind under no named
   kind is what set it apart ("feels soft and smooth"); no guess at all is what was made out
   ("looks hard, rough, fine and grippy"). Never "stuff".
5. **The doubt waits for a view of what is known** (#154): the other candidates, the broader
   kind and how each feature is known. Perception still sends all of them.

## Rationale
The owner wants the ping to read as the character's settled take on a surface, not its
reasoning. The candidates are knowledge for a fuller view, and showing them on every ping
read as contradiction ("looks like the soft stuff; could be stone"). Wording an unnamed kind
by the kind it is grouped under says what the character does know of it.

## Alternatives
| Option | Reason rejected |
|---|---|
| Keep "could be" (0130-1 point 5) | Reads as contradiction; the owner would rather assert the guess |
| A short marker of doubt ("probably stone") | Still doubt on every ping; the view is the place for it |
| "Soft, smooth stone" | Says the kind is a kind of stone, which perception doesn't believe |
| "The soft, smooth stuff" | "Stuff" says nothing; describing says what is known |

## Premortem
Six months on, this has failed. Why?
- **The player never sees doubt anywhere,** since the pattern draws the guess and the ping
  asserts it, so the chalk's lesson isn't visible until #154. *Warning sign:* playtesters
  don't touch a second wall (0130-1's own). *Then:* bring #154 forward, or add a quiet mark
  of doubt.
- **A guess by what was felt nearby reads as certain.** *Warning sign:* surprise when touching
  the rock beside the chalk turns it back to stone. *Accepted:* "looks like" against "feels
  like" still says which sense says so.
- **Descriptions get long** when much sets a kind apart. *Guard:* only what set it apart is
  worded.

## Consequences
- `bevy-client`: `worded` asserts the guess, words an unnamed kind by its broader kind or
  describes it, and never words the other candidates.
- Decision 0130-1 gains a "superseded in part" line.
