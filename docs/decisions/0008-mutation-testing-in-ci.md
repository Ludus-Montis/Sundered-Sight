# Decision 0008: Mutation testing reports unchecked game-sim code on PRs

- **Status:** accepted
- **Date:** 2026-12-18

> Superseded in part by Decision NNNN: the rule holds for every headless crate, not only `game-sim`.

## Decision
When a PR that changes `crates/game-sim/src` is ready for review, and on each later push
while it stays ready, CI runs `cargo-mutants` on the changed code only (`--in-diff`). It
reports the mutants no test caught in one sticky PR comment (`<!-- mutants -->`), each as
`path:line` and the change that survived. It is advisory: missed mutants never fail the
PR. A whole-crate run can be started by hand (`workflow_dispatch`); its results go to the
job summary and an artifact.

## Rationale
A test can run code without checking its result, and coverage can't tell. Mutation
testing can: it changes the code and sees whether any test notices. Done by hand on the
terrain step, it found two real gaps that every test had passed over: zero density read
as air, and the blend across y. Limiting it to changed `game-sim` code keeps it to
minutes, and it never builds Bevy. Adapted from Abhelm's Decision 0009-4, which runs it on
a label instead.

## Alternatives

| Option | Reason rejected |
|---|---|
| On a `mutants` label (Abhelm) | Easy to forget; changed `game-sim` code is small enough to run every time |
| Blocking on missed mutants | Some survivors are equivalent (the same behaviour by another route), so a person judges each |
| Nightly whole-crate runs | Nothing changes overnight that a PR didn't already check; a manual run covers audits |
| Coverage instead | Weaker: covered code can still go unchecked (issue #9 keeps coverage for later) |

## Consequences
- `.github/workflows/mutants.yml`, `.cargo/mutants.toml` (`game-sim` sources only,
  `--locked`), and `ci/mutants/` (report script and tests).
- `cargo-mutants` is pinned and installed in CI with `cargo install --locked`, then cached.
- A survivor is answered in the PR: a new test, or a note that it is equivalent.
