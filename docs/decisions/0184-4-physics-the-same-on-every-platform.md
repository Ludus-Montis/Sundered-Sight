# Decision 0184-4: Physics gives the same results on every platform

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (settles how deterministic Decision 0184-2's physics is, and Decision
  0184-3's determinism feature)

## Decision
1. **Physics gives the same results on every platform** (owner, 2026-12-31, choice B):
   Rapier's `enhanced-determinism` feature is on, and Decision 0184-2's job compares a hash
   of the parts' poses on Linux and Windows. Decision 0157-2's want 6, "the same hits give
   the same result", holds everywhere.
2. **Chaos comes in on purpose, not by platform:** a reload or a return reseeds the world
   (#158), so a fight needn't play out the same twice.
3. **The simulation's own trigonometry goes through one deterministic library,** `libm`, in
   every headless crate; a lint bans `std`'s transcendental float functions (`sin`, `cos`,
   `tan`, `atan2`, `exp`, `ln`, `powf` and the like) there. Arithmetic and `sqrt`, which IEEE
   754 fixes exactly, stay as they are.
4. **4.3 measures the cost again under heavy contact,** in the dungeon (Decision 0157-2's
   premortem).

## What the spike showed
A throwaway spike (2026-12-31, branch `chore/spike-physics-determinism`, never merged) ran
Decision 0157-2's figures in Rapier 0.36.1 on GitHub's Linux (Intel Xeon 6973P-C) and Windows
(AMD EPYC 7763) runners, four builds alternating over three rounds on one machine per
platform. Mean ms per 30 Hz tick:

| Figures | Linux f32 | det32 | f64 | det64 | Windows f32 | det32 | f64 | det64 |
|---|---|---|---|---|---|---|---|---|
| 2 | 0.054 | 0.057 | 0.060 | 0.060 | 0.100 | 0.101 | 0.111 | 0.113 |
| 10 | 0.254 | 0.268 | 0.288 | 0.284 | 0.465 | 0.470 | 0.518 | 0.524 |
| 20 | 0.516 | 0.547 | 0.601 | 0.595 | 0.924 | 0.951 | 1.051 | 1.050 |
| 50 | 1.386 | 1.458 | 1.595 | 1.590 | 2.325 | 2.374 | 2.626 | 2.624 |

- `enhanced-determinism` cost 0 to 6%; f64 cost 10 to 15% over f32.
- Every build repeated exactly on its own machine; only the deterministic builds matched
  across the two platforms.
- With `std`'s `f64::sin` driving the motors, the f64 deterministic build didn't match across
  platforms; with `libm::sin` it did. Hence point 3.
- Its figures barely met each other, so its times are below the trial's: heavy contact is
  untested (point 4).

## Rationale
The cost the owner was wary of is small, and determinism everywhere keeps close-up fights and
world history reproducible on any machine, and the tests exact. Seeds give the chaos wanted,
where it is wanted.

## Alternatives
| Option | Reason rejected |
|---|---|
| Two tiers: rules deterministic, physics the same per machine only | Saves at most 6%, and a fight that decided history couldn't be reproduced elsewhere |
| No determinism in physics (Rapier's parallel build) | Flaky tests, and the same hit differing on one machine |

## Premortem
Six months on, this has failed. Why?
- **Determinism cost more under heavy contact.** *Warning sign:* 4.3's measurement shows the
  deterministic build well above the plain one, say past 1.2×. *Then:* turn the feature off
  and fall back to two tiers; one flag.
- **Our own maths leaked nondeterminism,** as the spike's `sin` did. *Warning sign:* the hash
  job red after a change that adds maths. *Guard:* point 3's lint.
- **A Rapier upgrade changed results.** *Warning sign:* the hash job or the stumble tests
  change on a version bump. *Guard:* the pinned version (Decision 0184-3).

## Consequences
- 4.3's first PR turns on `enhanced-determinism` in `physics` and adds the Linux and Windows
  hash job.
- The lint of point 3 goes into the headless crates' `clippy.toml` (`disallowed-methods`) no
  later than 4.3's first PR. With it, `form`'s sRGB decoding (`powf` in
  `perceived_colour.rs`, which feeds sight's evidence) moves to `libm`. `mesh-cases`, test
  and benchmark support only, may keep `std`'s with an `#[expect]` giving that reason.
