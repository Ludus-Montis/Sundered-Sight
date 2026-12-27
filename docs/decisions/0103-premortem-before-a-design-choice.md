# Decision 0103: A design choice gets a premortem before the owner makes it

- **Status:** accepted
- **Date:** 2026-12-27

## Decision
When an agent sets out the options for a design choice (`CLAUDE.md`, "Ask before deciding
design"), it also runs a premortem on the option it recommends, and on any other option
the owner leans towards. It supposes the option was chosen and has failed six months on,
and says why. Each reason is concrete: a feature, a change or a scale that the option
handles badly. Each also says what would warn of it, or when the choice should be looked
at again. The owner chooses after reading it.

The premortem is recorded with the choice:
- **A Decision** has a `## Premortem` section after `## Alternatives`. It lists the ways
  the chosen option could fail and, for each, the warning sign, or what the Decision
  accepts by taking the risk. A Decision with no real risk says so in one line, with the
  reason.
- **A choice settled in a spec** (a "Settled" entry) carries the risks that most shaped
  it in a line or two.

The Claude review in CI (Decision 0007) gains a `premortem` criterion. A Decision the PR
adds, including one that supersedes another, fails if it has no `## Premortem` section,
or if the section is empty. It gets a `warn` when the reasons are generic ("it might not
scale", "requirements could change") and don't name what would break. The criterion is
`n/a` when the PR adds no Decision. The review remains advisory.

## Rationale
The options table answers "why this over that?", but not "how will this one let us
down?" A premortem asks that question at the point where a choice is cheapest to change.
It caught real problems in slice 3a's split: asked for on one option, it found six ways
that option could fail, three of them in things the game is expected to have (taking
over another body, loading a save, death). It wasn't part of the process, though, so it
happened only when the owner thought to ask. Writing it into the Decision keeps the
risks next to the choice. When a warning sign appears, the Decision that accepted the
risk is easy to find, and so is its superseding.

## Alternatives

| Option | Reason rejected |
|---|---|
| Run it only when the owner asks | What happened before: it was skipped when nobody thought to ask |
| Run it in the conversation, but don't record it | The risks are lost when the session ends, and a later agent can't see what was accepted |
| Fold it into `## Consequences` | Consequences describe what follows if the choice works; the risks get mixed in and are hard to find |
| A premortem on every option | Long, and the owner reads on a phone; the recommended and leaned-towards options are the ones that might be chosen |
| Have CI check the heading with a script | It can check that the heading exists, not that the reasons are real; the review can judge both |

## Premortem
Six months on, this rule has failed. Why?
- **It became a ritual.** The sections say "requirements could change" and nothing
  more. *Warning sign:* review `warn`s on generic reasons that nobody acts on. The
  criterion's `warn` exists for this.
- **It slowed small choices down.** A naming choice gets six failure modes. *Accepted:*
  one line is allowed when there is no real risk, and a choice too small for a Decision
  needs no section.
- **Choices settled in specs slipped past it.** The review checks Decisions only.
  *Warning sign:* a spec's "Settled" entry is later superseded for a reason that was
  visible at the time. Then the review should check specs too.
- **The risks were recorded but never revisited.** *Warning sign:* a later PR runs into
  a risk a Decision named, and nobody cites that Decision. The fix would be for the
  review to look up risks the diff touches, which is more than this Decision asks.

## Consequences
- `CLAUDE.md`'s "Ask before deciding design" asks for the premortem.
- `.github/claude-review-prompt.md` has the `premortem` criterion. The prompt is read
  from the base commit, so the criterion applies from the first PR after this one merges.
- Decisions on `main` and in open PRs before then are not changed: Decisions are
  append-only.
