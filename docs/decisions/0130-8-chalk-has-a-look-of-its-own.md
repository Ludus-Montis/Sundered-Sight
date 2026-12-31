# Decision 0130-8: Chalk has a look of its own; touch confirms and corrects it

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, spec 0130's premise and its settled point 2 (chalk "looks just like
  the rock around it", sharing grey stone's appearance); 3b.3b settled points 2 and 8 (a
  stretch reaches 2 m from its patch, and rock beside the chalk is guessed soft past the seam)

> Superseded in part by Decision 0130-9: points 3 and 4, a touch teaches the whole look; no
> stretches.
>
> Superseded in part by Decision 0130-13: point 5, the ping names a look's colour from OKLab,
> not only its lightness.

## Decision
1. **What the slice teaches** (owner, 2026-12-31): not "surprise, it is another material", but
   that sight makes out what it can and expects a thing to be as it looks, and interacting
   shows the differences. Seen, the chalk is a light stone; touched, it is confirmed smooth and
   fine as it looked, and found softer than stone usually is.
2. **Chalk has its own appearance, `white_stone`:** colour `#ecebe4`, paler than grey stone; its
   apparent texture as chalk truly is (roughness 0.4, coarseness 0.1, slipperiness 0.35), and an
   apparent hardness of 6, so it looks hard and fits stone at first sight. Rock keeps
   `grey_stone`.
3. **A stretch is the whole surface joined to its patch through that look,** within the
   patch's region and its neighbours, with no reach in metres. Touching the chalk guesses
   exactly the chalk, and a patch of rock beside it can't reach it, being another look.
4. **A stretch left with no samples is dropped,** its belief removed.
5. **The ping words a look's lightness** when it is well off the middle (owner): "white" at an
   OKLab lightness of 0.9 or more, "dark" at 0.4 or less, nothing between; so chalk "looks like
   white stone" and grey rock "looks like stone". Words come from the colour sight made out,
   in the client; they decide nothing.

## Rationale
With one appearance for both, perception could never see where the chalk ends: its guess bled
past the seam and touching rock took it back (the owner's play of 3b.3c). A look of its own
gives the seam to sight, which is how a person knows where a pale band of stone ends. It also
suits what the owner wants the slice to say: the eyes are partly right and partly wrong, and
touch sorts which.

## Alternatives
| Option | Reason rejected |
|---|---|
| One look, no contiguity | The chalk's area is never revealed; only a 0.5 m patch changes |
| One look, a shorter reach that later patches can't take | Still crosses the seam, which nothing can see |
| Colour unworded | Both read "looks like stone"; only the drawing shows the chalk is paler |
| A taught "white stone" kind | Kinds don't describe colour yet (3b.3b settled point 2) |

## Premortem
Six months on, this has failed. Why?
- **The difference is too visible,** so the chalk is avoided or pointed at before it is
  touched. *Warning sign:* playtesters treat it as different at first sight. *Then:* narrow
  it in content.
- **The difference is too faint** to find the seam. *Warning sign:* the chalk's edge can't be
  told even after touch. *Then:* widen it in content.
- **A whole joined look is large,** so one patch on a long rock wall traces all of it.
  *Warning sign:* a hitch on a new patch. *Bounded:* the patch's region and its neighbours.
- **Lightness thresholds feel arbitrary.** *Warning sign:* a content tweak changes a look's
  word. *Then:* move them into content, or make them relative to a kind's usual look.

## Consequences
- `content`: a `white_stone` appearance; chalk names it.
- `perception`: contiguity has no reach; an emptied stretch is removed.
- `bevy-client`: `worded` words lightness.
- Tests of the room that assumed one look for chalk and rock change.
