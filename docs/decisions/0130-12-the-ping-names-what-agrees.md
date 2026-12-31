# Decision 0130-12: The ping names what the senses agree on

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-7 points 1 and 2 ("looks like" before every guess);
  Decision 0130-11 point 2's wording of a guess no later sense disputes

## Decision
1. **Where no later sense disputes the guess, the ping is the kind's name alone** (owner,
   2026-12-31): "stone", "earth", and a look's lightness by sight, "white stone". Touching the
   floor or the grey walls leaves them "earth" and "stone". An unnamed kind is what set it
   apart under the named kind it is grouped under ("soft, smooth rock"), else just what set it
   apart ("soft and smooth").
2. **Where a later sense found another kind, both senses are told,** each with its verb, on
   lines of their own (Decision 0130-10 point 3): "looks like white stone", then "felt soft and
   smooth".
3. **With no kind to name,** the ping stays what was made out, each run under its sense's verb
   ("looks hard, rough, fine and grippy"), since it can mix senses.
4. **Naming (3b.3d) is deferred** to #149 (owner): slice 3b ends with 3b.3c.

## Rationale
The first sense's guess is the belief (Decision 0130-11); saying "looks like" before every
surface hedges what the character takes as settled. The verbs earn their place only where the
senses part, which is the slice's lesson.

## Alternatives
| Option | Reason rejected |
|---|---|
| "Looks like" on every guess (as built) | Hedges what is settled; the difference doesn't stand out |
| A comma instead of a new line when senses part | The owner's earlier choice of a line each is kept |

## Premortem
Six months on, this has failed. Why?
- **A bare name reads as truth, not belief:** players take "stone" as the game's word on it.
  *Warning sign:* surprise that "stone" was wrong reads as a bug. *Then:* a quiet marker of how
  it is known, or the view of #154.
- **Bare descriptions read oddly:** "soft and smooth" with no kind or verb. *Warning sign:* an
  unnamed kind under no named one comes up in play. *Then:* name it (#149), or give it a noun.
- **Lightness words multiply** with more colours ("dark white stone"?). *Warning sign:* two
  colour words wanted at once. *Then:* #153's wording review.

## Consequences
- `bevy-client`: `worded` names a guess no later sense disputes; verbs only where they part.
- `docs/roadmap.md`, spec 0130: 3b.3d deferred to #149.
