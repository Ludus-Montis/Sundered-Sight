# Decision 0080: Every headless crate keeps the simulation's rules

- **Status:** accepted
- **Date:** 2026-12-21
- **Supersedes:** in part, Decisions 0006, 0008 and 0043 (their scope, `game-sim`)

## Decision
The rules that so far held only for `game-sim` hold for every headless crate of Decision
0020-1: `quantities`, `observation`, `game-sim`, `perception`, `api` and `play`. They are:
- the lints in `game-sim`'s `Cargo.toml`: no `unwrap`, `expect`, `panic`, indexing,
  unordered collections or `float_cmp` outside tests, and missing docs warned;
- the size limits of Decision 0006: 40 lines per function, 300 per non-test source file;
- mutation testing of changed code on ready PRs (Decision 0008);
- the complexity review's failing verdict for unexplained super-linear costs (Decision
  0043);
- their tests in pre-commit;
- cloud sessions may compile them (`guard_session_builds.py`, `stop_lint.py`).

`bevy-client` and `game` keep the engine spike's rules: workspace lints, no size limits,
and complexity warnings only. Each crate gets its rules in the PR that creates it (spec
0006), so no tooling names a crate before it exists.

## Rationale
The crates split out of `game-sim` (units, evidence, beliefs, the session) carry the same
duties it did: they run every tick or feed what does, so they must not panic, must stay
deterministic, and must stay small and cheap as the world grows. Moving code out of
`game-sim` shouldn't loosen the rules that held it. Cloud sessions pair on these crates,
so they need to build them; Bevy stays out of cloud sessions as before.

## Alternatives
| Option | Reason rejected |
|---|---|
| Strict rules for `game-sim` only | Moving `spatial` into `quantities` would quietly drop them; cloud sessions couldn't build the new crates |
| Strict rules for every crate, the client too | Bevy code panics on setup by design, and its systems don't fit 40 lines; mutating it means building Bevy |
| Decide crate by crate as each arrives | The same question five times, with the same answer |

## Consequences
- Each new headless crate's `Cargo.toml` carries `game-sim`'s `[lints]` table, and its
  folder joins `ci/size_check.py`, `.cargo/mutants.toml` and `mutants.yml`, pre-commit's
  test and size hooks, and `SESSION_CRATES` in both hooks.
- `CLAUDE.md` says "the headless crates" where it said `game-sim`.
