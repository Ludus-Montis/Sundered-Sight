# Claude review in CI

Decision 0007: when a PR is opened ready or marked ready,
`.github/workflows/claude-review.yml` has Claude review it read-only against
`.github/claude-review-prompt.md` (DRY, SOLID and the `CLAUDE.md` non-negotiables). The
prompt is read from the PR's base commit, so a PR can't rewrite its own reviewer; the PR's
own copy is used only while the base has none.

| File | What |
|---|---|
| `claude_review.py gate` | Whether a `CLAUDE_CODE_OAUTH_TOKEN` or `ANTHROPIC_API_KEY` secret is set; without one the job passes with a notice. |
| `claude_review.py save <review>` | Writes the `review` field of Claude's structured output to the file. Claude has no file-writing tool, so the workflow chooses the path. |
| `claude_review.py comment <review>` | Turns that review into one sticky comment (`<!-- claude-review -->`) and one verdict label, `ai-review:approve` or `ai-review:changes`. A review without a `Verdict:` line fails the step. |
| `review_guard.py <root>` | The PreToolUse hook Claude runs under: no file writes, reads and searches only inside the checkout (never `.git`), and only `git diff`/`log`/`show` and `gh pr view` with the flags in its `FLAGS` table; other arguments must be revisions or paths inside the checkout. Staged from the base commit, like the prompt. |
| `test_*.py` | Their tests: `python3 -m unittest discover -s ci/review` |

Checkout doesn't persist the token in `.git/config`. The review is advisory: no required
check, and the owner merges. A fork's PR gets no secrets, so it is skipped with the same
notice. Adapted from Abhelm's `claude-review`.
