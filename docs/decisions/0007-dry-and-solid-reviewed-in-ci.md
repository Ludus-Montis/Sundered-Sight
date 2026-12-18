# Decision 0007: Code follows DRY and SOLID, judged by a review in CI

- **Status:** accepted
- **Date:** 2026-12-18

## Decision
Code in `game-sim` follows these principles:
- **DRY:** each rule or calculation lives in one place. A second copy is extracted and
  named for what it does. A helper lives beside its only caller and moves to its own named
  module once three modules need it.
- **Single responsibility:** each function, type and module does one thing, and its name
  says what. A name that needs "and" is two things.
- **Open/closed:** new behaviour (a material, a shape) extends a type or trait rather than
  editing many shipped functions.
- **Liskov substitution:** every implementation honours its trait's documented contract.
  A trait with two or more implementations gets one shared contract test.
- **Interface segregation:** traits stay small, with no stub implementations.
- **Dependency inversion:** dependencies point from frontends to the simulation, never
  back.

A Claude review in CI judges them when a PR is ready for review (opened ready, or a draft
marked ready). It reviews against `.github/claude-review-prompt.md` read from the base
commit, and leaves one sticky comment with a verdict label, `ai-review:approve` or
`ai-review:changes`. The review is advisory; the owner decides whether to merge. Other
code (spikes, tooling) gets warnings only.

## Rationale
Size limits (Decision 0006) can't tell whether a piece does one thing under a clear name;
that needs judgement. A reviewer that starts cold and reads only the diff and these rules
gives a view independent of the session that wrote the code. Adapted from Abhelm's
`claude-review` workflow (its Decision 0002-16).

## Alternatives

| Option | Reason rejected |
|---|---|
| Owner review only | The owner reviews anyway; this adds a consistent checklist before them |
| Blocking check | AI verdicts vary from run to run; the owner already gates the merge |
| Review on every push | Costly and noisy on drafts; ready-for-review is when a verdict matters |

## Consequences
- `.github/workflows/claude-review.yml`, `.github/claude-review-prompt.md` and
  `ci/review/` (with tests).
- The reviewer is read-only by construction: it returns its review as structured output
  with no file-writing tool, and a PreToolUse hook (`ci/review/review_guard.py`) keeps it
  to the checkout and to plain `git diff`/`log`/`show` and `gh pr view`.
- It authenticates with a `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_API_KEY` repository
  secret; without one, the job passes with a notice.
- `CLAUDE.md` Non-negotiables carry a DRY and SOLID line.
