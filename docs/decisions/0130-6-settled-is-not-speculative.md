# Decision 0130-6: Settled is not speculative

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** in part, Decision 0094-1 point 2 (a new property kind arrives together
  with the rule that reads it); changes CLAUDE.md's "No speculative features"

## Decision
1. **Speculative means not yet settled with the owner** (owner, 2026-12-29). What a step's
   settled choices name is in scope for that step, even before a rule reads all of it: 3b.3's
   three texture axes, read by touch and sight now and by digging or wear later.
2. **Whole systems no step has settled still wait:** planes, manifestation, fluids, collapse
   and so on, until a slice needs them and they are settled.
3. **A settled piece that nothing reads yet has an issue** naming the rule that will read it,
   so it is neither forgotten nor left to rot.
4. **A property kind arrives with a settled step,** in place of 0094-1 point 2's "together
   with the rule that reads it"; the rest of that point stands.
5. **CLAUDE.md's rule reads:** "No speculative features. Speculative means not settled with
   the owner: what a step's settled choices name is in scope, and a piece nothing reads yet
   has an issue naming the rule that will (Decision 0130-6). Whole systems no step has settled
   (planes, manifestation, fluids, collapse and so on) wait until a slice needs them."

## Rationale
The old rule kept cutting discussions of touch short: texture's axes, provenance on patches
and a sight acuity were each settled, then put off because no rule read them yet, and lost
between issues. What the rule guards against is building what nobody has decided on. A choice
made with the owner, with its premortem, is not a guess about the future.

## Alternatives
| Option | Reason rejected |
|---|---|
| Seams allowed: cheap extension points (types, fields, enum cases), marked, with no rule behind them | Seams pile up as half-built features |
| Keep the rule as it was | Keeps cutting settled ideas short; they are lost between issues |

## Premortem
Six months on, this has failed. Why?
- **Steps grow and stop ending in something playable.** *Warning sign:* a step's PR past about
  1,500 lines, or a step with nothing new to run. *Then:* split it; "playable slices over
  infrastructure" still holds.
- **Settled but unread pieces rot.** *Warning sign:* a field nothing reads two slices on.
  *Guard:* point 3's issue; a piece whose issue is closed unread is removed.
- **"Settled" stretches to anything discussed.** *Warning sign:* code citing a conversation,
  not a Decision or a spec. *Guard:* settled means written in a Decision or a spec's settled
  points.

## Consequences
- CLAUDE.md's non-negotiable changes as point 5 says, in this PR.
- Decision 0094-1 gets a "superseded in part" line.
