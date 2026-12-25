# Decision 0098: A numbered doc takes the number of the issue that captures it

- **Status:** accepted
- **Date:** 2026-12-25
- **Supersedes:** Decision 0015

## Decision
Every numbered doc (specs, Decisions, and any numbered kind added later) is named
`NNNN-slug.md`, where `NNNN` is the number of the issue that captures it, zero-padded to
four digits. A doc with no issue, such as a choice made while a PR is under way, takes the
number of the PR that adds it, as Decision 0015 had it. Several docs of one kind for one
number are numbered in parts, `NNNN-1-slug.md`, `NNNN-2-slug.md`, each slug starting with a
letter. A spec and a Decision may share a number: that is the point, they share the issue.

A PR names the issues its docs are numbered after in its body, with a closing or referring
keyword (`Closes #84`, `Refs #88`); the PR template has an Issue section for it.
`ci/doc_numbers.py` checks every PR: each spec or Decision it adds carries the PR's number
or that of an issue it links, and no two of a kind share one (`NNNN` or `NNNN-k`, and never
a number both whole and in parts). `ci/number_docs.py <number>` renames a PR's placeholder
docs and the references to them, and leaves the convention's own examples alone.

Specs 0001–0007 and the Decisions before this one keep their numbers.

## Rationale
- Specs were numbered next-free, the race Decision 0015 removed for Decisions: spec 0007
  was drafted as 0006 and renumbered when another PR took 0006.
- Most work is captured as an issue before it starts (labels `captured`, `proposal`), so
  its number is known up front: no placeholder, no rename once the draft PR is open.
- One number ties the issue, its spec, its Decisions and their PR together, so each can be
  found from the others.
- Issues and PRs share one number sequence on GitHub, so issue numbers are as unique as PR
  numbers, and the PR fallback can't clash with them.

## Alternatives

| Option | Reason rejected |
|---|---|
| Keep PR numbers, number specs by PR too | The number is unknown until the draft is open, and the issue that captured the work is lost from the name |
| Always require an issue | Ceremony for a small Decision that arises inside a PR |
| Accept only issues a PR closes | A Decision drawn from a proposal issue that stays open couldn't take its number |
| Next free number for specs | The race above |

## Consequences
- A new numbered kind is one entry in `KINDS` in `ci/doc_numbers.py`.
- `ci/doc_numbers.py` also reads the PR body, so `pr-lint.yml` re-runs when the body is
  edited (it already runs on `edited`).
- `CLAUDE.md` says how to number a doc.
- Two open PRs that link the same issue can each add a doc of one kind with its number, and
  each passes on its own: the race this Decision removes for PR numbers returns for a shared
  issue. It is caught only when one PR has the other's doc, after a merge from `main`.
  Work on one issue normally goes in one PR, or in a stack, which shares one tree.
