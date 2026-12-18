# Claude review in CI

Decision 0007: when a PR is opened ready or marked ready,
`.github/workflows/claude-review.yml` has Claude review it read-only against
`.github/claude-review-prompt.md` (DRY, SOLID and the `CLAUDE.md` non-negotiables). The prompt is read from the PR's base commit, so a PR can't
rewrite its own reviewer; the PR's own copy is used only while the base has none.

| File | What |
|---|---|
| `claude_review.py gate` | Whether a `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_API_KEY` secret is set; without one the job passes with a notice. |
| `claude_review.py comment <review>` | Turns Claude's `review.md` into one sticky comment (`<!-- claude-review -->`) and one verdict label, `ai-review:approve` or `ai-review:changes`. A review without a `Verdict:` line fails the step. |
| `test_claude_review.py` | Its tests: `python3 -m unittest discover -s ci/review` |

The review is advisory: no required check, and the owner merges. A fork's PR gets no
secrets, so it is skipped with the same notice. Adapted from Abhelm's `claude-review`.
