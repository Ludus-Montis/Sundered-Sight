# Decision 0015: A Decision is numbered after the PR that adds it

- **Status:** accepted
- **Date:** 2026-12-18

> Superseded by Decision 0098: specs and Decisions take the number of the issue that captures them, or their PR's when there is none.

## Decision
A new Decision file is named `NNNN-slug.md`, where `NNNN` is the number of the PR that
adds it, zero-padded to four digits; a PR that adds several numbers them in parts,
`NNNN-1-slug.md`, `NNNN-2-slug.md`, with each slug starting with a letter. Open the PR as a
draft first to learn the number.
Decisions 0001–0008 keep their numbers, except the duplicate route Decision, merged as a
second 0006, which becomes 0009: issue #9 holds that number, so no PR can take it.
Append-only covers what a Decision says; correcting its file number to resolve a clash
isn't a change to it. `ci/decision_numbers.py` checks every PR: a Decision it adds
carries its number, and no two Decisions share one (`NNNN` or `NNNN-k`, and never a number
both whole and in parts).

## Rationale
Taking "the next free number" on a branch fails once PRs are open at the same time: PR #5
(the route) and PR #6 (size limits) both took 0006, each passed CI on its own, and both
merged. PR numbers are unique, so numbering after the PR makes that clash impossible
rather than detected after the fact. Parallel sessions now open PRs side by side, so the
race is ordinary, not rare.

## Alternatives

| Option | Reason rejected |
|---|---|
| Next free number, plus a duplicate check | Two open PRs still clash unless every merge first updates from `main` |
| Require branches to be up to date before merging | A merge from `main` before every merge, to protect one folder |
| Renumber the size-limits Decision instead | Eight references, against the route's two |

## Consequences
- Numbers have gaps; they still sort in the order Decisions were proposed.
- `ci/decision_numbers.py` (with tests) runs in `pr-lint.yml`. A rename isn't a new
  Decision, so renumbering an old one is held only to the no-duplicates rule.
- `CLAUDE.md` says how to name a Decision.
