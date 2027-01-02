# Decision 0184-3: `physics` adapts Rapier

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (takes up #51 and #28's "own integrator or Rapier")

> Superseded in part by Decision 0184-17: point 1, Rapier is adapted in `physics-rapier`, behind `physics`'s trait.

## Decision
1. **`physics` adapts Rapier** (owner, 2026-12-31, choice A), from 4.3 (Decisions 0157-2,
   0184-2). It can be swapped later behind the same crate (owner).
2. **The version is pinned,** and an upgrade is a PR of its own (Decision 0184-2's
   premortem).
3. **Which build** (f32 or f64) is 4.3's, measured against Decision 0157-2's trial. Whether
   `enhanced-determinism` is on follows from how deterministic physics must be, settled
   separately.

## Rationale
Rapier is pure Rust, so it builds wherever `cargo` does, in CI, cloud sessions and on the
owner's machine, with nothing more to install. It has joints with motors and limits,
including multibody joints meant for articulated figures, an f64 build that matches the
simulation's quantities, and an opt-in cross-platform determinism
(<https://rapier.rs/docs/user_guides/templates/determinism/>). Decision 0157-2's trial ran
this body's shape in it.

## Alternatives
| Option | Reason rejected |
|---|---|
| Jolt, through Rust bindings (`oxijolt`, `rolt`) | A C++ toolchain, CMake and libclang everywhere; `unsafe` FFI under our code; small binding projects; untried here |
| Avian | Built for Bevy, with no standalone use: it would put Bevy in the simulation |
| Our own solver | Ruled out by Decision 0184-2 as too much before 4.3; a separate proposal may revisit it |

## Premortem
Six months on, this has failed. Why?
- **Too slow once deterministic.** *Warning sign:* 4.3's measurement in the dungeon is well
  above the trial's 0.3 ms for two figures. *Then:* fewer iterations or parts, or a lower
  physics rate for figures far away.
- **Determinism leaked anyway.** *Warning sign:* the same scene diverging where it must not.
  *Then:* find the diverging input, often our own trigonometry, and route it through
  deterministic maths.
- **Its joints couldn't make a believable stagger.** *Warning sign:* limbs bending the wrong
  way, or jitter at a joint's limit. *Then:* joints composed per axis, or stiffer motors
  (Decision 0157-2's premortem).
- **An upgrade broke the tuning.** *Warning sign:* a version bump changes the stumble tests.
  *Guard:* point 2.

## Consequences
- 4.3's first PR adds `rapier3d` (or `rapier3d-f64`) to `physics` only.
