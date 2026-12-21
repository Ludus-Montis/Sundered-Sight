# Decision 0006: Functions and source files have a size limit in game-sim

- **Status:** accepted
- **Date:** 2026-12-18

> Superseded in part by Decision NNNN: the rule holds for every headless crate, not only `game-sim`.

## Decision
In `crates/game-sim`, a function has at most 40 lines and a source file at most 300. Test
files (`tests/`, `*.tests.rs`) are exempt from the file limit. Machines enforce both; the
engine spikes are exempt.

## Rationale
A limit is a cheap signal, not proof of good structure. A long function or file usually
does several jobs, and splitting `surfaces_at` exposed the interpolation it repeated from
`sample`. A short one can still do two jobs, so whether each piece does one thing is
judged by review (Decision 0007). Test files grow by adding cases, not responsibilities,
so a file limit there would only force arbitrary splits. The thresholds are Abhelm's (its
Decision 0093-1).

## Alternatives

| Option | Reason rejected |
|---|---|
| Review by eye only | Drifts; machines check everything else here |
| Clippy's default (100 lines) | Lets through functions that do several jobs |
| Count test files too | Forces arbitrary splits of growing test areas |

## Consequences
- `clippy.toml` sets `too-many-lines-threshold = 40`; `game-sim` denies
  `clippy::too_many_lines`. It applies to test functions too: Clippy can't exempt them
  cleanly, and a long test usually wants a helper.
- `ci/size_check.py` (with its tests) fails on a non-test `game-sim` `.rs` file over 300
  lines, in CI and pre-commit.
- A justified exception uses `#[expect(clippy::too_many_lines, reason = "…")]`. A
  threshold change needs a new Decision.
