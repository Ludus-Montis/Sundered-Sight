# Decision 0038: A character faces the last direction it walked, and touches that way

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none

## Decision
A character has a **facing**: a horizontal direction it keeps until it walks another way.
It becomes the horizontal part of each `Walk` intent the character carries out; standing
still keeps it. Its value before the first walk is settled in step 3.2's spec. Touch (step 3.2, Decision 0018-2) acts
along the facing: it reaches for the nearest surface in that direction, within arm's reach.

## Rationale
"Touch the wall in front of you" needs a front. Taking it from the last walk adds no
controls: the player walks up to a wall and presses the touch key, as they would expect.
It is simulation state, not presentation, so the same rule serves every entity and is
testable without a frontend.

## Alternatives
| Option | Reason rejected |
|---|---|
| Click a tile within reach | A second way to aim, and a pointer the touch rule would have to turn into a direction anyway |
| Facing as its own control (turn on the spot) | More input for no gain yet; can sit on top later as an intent that only turns |
| Touch every surface within reach | Not a choice: the player couldn't pick which wall to test (Decision 0018-1 keeps touch deliberate) |

## Consequences
- Facing arrives with touch in step 3.2, whose spec tests both. Walking (step 2.2, PR #37)
  needs no change until then.
- A frontend can show the facing (a marker's direction) from what the API gives it.
