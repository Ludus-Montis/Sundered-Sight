# Decision 0130-9: A touch teaches the whole look

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-5 point 8 (a look's guess fixed from its first
  match; a learned kind guessed only near where it was felt); Decision 0130-8 points 3 and 4
  (a stretch is the surface joined to its patch through its look); spec 0130 3b.3b settled
  points 2 and 8 (contiguity and `Stretch` beliefs)

> Superseded in part by Decision 0130-10: points 1 and 4, a look's guess stays sight's and is
> drawn as it looks; what was felt is told beside it.
>
> Superseded in part by Decision 0169-2: point 1, a look keeps one finding per sense, made
> out under its best conditions, not its last patch's.

## Decision
1. **A look is taken to be what it was last felt as** (owner, 2026-12-31, after the frame
   drops of 3b.3c). When a new patch on a look is taken to be a kind, that kind becomes the
   look's guess everywhere the look is seen, by touch, felt elsewhere; the look is taken to be
   like what was felt there, and drawn so. The kind it was taken for before stays among its
   others. Until a patch on it is felt, a look keeps its guess by sight.
2. **Expectation follows the guess.** A new patch on a look is judged against the look's
   guess as it now stands: once the white stone is felt soft, touching it again surprises
   nothing.
3. **No stretches.** Contiguity and `Stretch` beliefs go: what was guessed of a stretch is now
   guessed of its look. A patch keeps its own reading, by touch, felt there.
4. **`Guess::nearby` becomes `Guess::elsewhere`:** whether the guess is by what was felt
   elsewhere on the look, rather than here. The ping words it as before ("looks like soft,
   smooth rock").

## Rationale
Tracing a stretch walked every joined sample of a look: about 5,000 for the room's grey rock,
on every new patch, and the client looked through the stretches for every quad it drew. In a
dev build that cost up to 69 ms a tick while walking along the walls. Since Decision 0130-8,
looks are what tell materials apart, so the joined surface of a look added little the look
itself doesn't say. Taking the whole look costs one reading per patch, whatever the size of
the room, and the client draws a face by its look as it already does.

## Alternatives
| Option | Reason rejected |
|---|---|
| Joined pieces of each look, worked out once per region | Keeps the per-stretch guess, at the cost of more state to keep in step with the terrain |
| Tracing with a reach, plus indexes in the client | The learned area stops at the reach, not where the material does |

## Premortem
Six months on, this has failed. Why?
- **Two materials share a look,** so a touch of one relabels the other everywhere, and the
  guess flips each time either is touched. *Warning sign:* content gives two materials one
  appearance, or a playtester sees far rock turn soft after touching chalk. *Then:* give them
  looks of their own, or bring back a per-piece guess (the joined pieces above).
- **A whole look changes at once,** a large and sudden redraw on the first touch. *Warning
  sign:* a hitch on a look's first patch. *Bounded:* a look's faces are redrawn only when its
  substance changes (spec 0130, 3b.3c settled point 3).
- **"Felt elsewhere" overreaches:** a touch in one cave decides a look in a far one.
  *Warning sign:* a guess the character could not have reason to hold. *Then:* tie the guess
  to the regions near where it was felt.

## Consequences
- `view`: `BeliefContent::Stretch` goes; `Guess::nearby` becomes `elsewhere`.
- `perception`: contiguity and stretches go; a look holds what it was last felt as.
- `host`, `game`: nothing sends or expects stretches.
- `bevy-client`: `Known` holds patches and looks; a face is drawn by the patch reaching it,
  else its look.
