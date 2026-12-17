# Decision 0002: World distances are finite f64 metres behind a newtype

> Superseded in part by Decision 0003 on 2026-12-16 (positions use `WorldCoordinate`).

- **Status:** accepted
- **Date:** 2026-12-16
- **Supersedes:** none

## Decision
`WorldDistance` holds metres as an `f64` in a **private** field. It is always finite and
within a world limit: its constructor returns an error otherwise, so no NaN or infinity
enters simulation truth. `WorldPosition` is three `WorldDistance`s (x, y, z, where z is
physical elevation). Time will be integer ticks when it arrives (as in Abhelm 0004-3).

## Rationale
Plain maths (sqrt, trig) keeps the spatial and physics code readable, and same-build
determinism is enough for a single-player game: replays on the same build are exact.
At the scales planned, f64 precision is far finer than anything simulated (around a
nanometre at Earth's radius). The private field means switching to fixed point later
changes one module, not its callers. Abhelm made the same choice (its Decision 0004-4).

## Alternatives
| Option | Reason rejected |
|---|---|
| Fixed-point `i64` | Bit-exact across platforms, hashable, exact voxel lookup; but integer sqrt and overflow care everywhere, for cross-platform replay not needed yet |
| Fixed-point positions, f64 derived values | Two representations to keep straight before either has proved necessary |
| `uom` units crate | Heavy compile times and generic-heavy errors for the few quantities needed |

## Consequences
- No `Eq`/`Hash` on `WorldDistance` from `derive`; positions are not map keys directly.
  Terrain keys come from discretising positions (integer cell coordinates).
- Sums over many values run in a fixed order; no parallel float reductions in outcomes.
- Transcendental functions (`sin`, `exp`, …) may differ between Windows and Linux builds.
  Cross-platform replay or lockstep multiplayer would need a new Decision.
