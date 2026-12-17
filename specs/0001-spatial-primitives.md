---
status: green
---

# Spec 0001: Continuous spatial primitives

Handover Step C. The first simulation-domain code: where things are, how far apart they
are, and whether a place is inside a region. Builds on Decisions 0002 (finite f64 metres)
and 0003 (coordinates and distances are separate types).

**Unlocks:** the terrain interface (Step D) samples by `WorldPosition` and covers regions
by `WorldBounds`; continuous player movement in the Bevy spike can follow later.

## Who writes what
The agent drafts this spec and the tests in `crates/game-sim/tests/spatial.rs`. The owner
writes the production code in `crates/game-sim/src/`. Proposals are welcome either way.

## Public API the tests assume
Everything under `game_sim::spatial`:

| Item | Shape |
|---|---|
| `WorldCoordinate` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`; private `f64` metres, signed, within ±limit |
| `WorldCoordinate::from_metres(f64) -> Result<WorldCoordinate, CoordinateError>` | Validating constructor |
| `WorldCoordinate::metres(self) -> f64` | Read the value back |
| `WorldCoordinate::LIMIT_METRES: f64` | Largest magnitude a coordinate may have (suggested `1.0e9`) |
| `CoordinateError` | `Debug`, `PartialEq`; variants `NotFinite`, `OutOfRange` |
| `WorldDistance` | `Copy`, `Debug`, `PartialEq`, `PartialOrd`; private `f64` metres, finite, never negative |
| `WorldDistance::from_metres(f64) -> Result<WorldDistance, DistanceError>` | Validating constructor |
| `WorldDistance::metres(self) -> f64` | Read the value back |
| `DistanceError` | `Debug`, `PartialEq`; variants `NotFinite`, `Negative` |
| `WorldPosition` | `Copy`, `Debug`, `PartialEq`; `pub x, y, z: WorldCoordinate` |
| `WorldPosition::new(x, y, z)` | Plain constructor (each part is already valid) |
| `WorldPosition::distance_to(self, other) -> WorldDistance` | Straight-line 3D distance; **infallible** |
| `WorldBounds::new(min, max) -> Result<WorldBounds, BoundsError>` | Validating constructor |
| `BoundsError` | `Debug`, `PartialEq`; variant `Inverted` |
| `WorldBounds::contains(self, WorldPosition) -> bool` | Containment query (`Copy`, taken by value) |

## Requirements and acceptance criteria
Each line is one test in `spatial.rs` (test names in brackets).

### R1: A world coordinate is a signed, finite place on one axis, within the world limit
- Given 2.75 m, then it reads back 2.75 m. [`coordinate_keeps_fractional_metres`]
- Given -3.5 m, then it reads back -3.5 m: coordinates can be negative. [`coordinate_keeps_negative_metres`]
- Given NaN, +∞ or -∞, then construction fails with `NotFinite`. [`coordinate_rejects_nan`, `coordinate_rejects_infinities`]
- Given exactly ±`LIMIT_METRES`, then it is accepted. [`coordinate_accepts_the_world_limit`]
- Given twice the limit (either sign), then it fails with `OutOfRange`. [`coordinate_rejects_beyond_the_world_limit`]
- Same metres are equal, different metres are not; they order by metres. [`coordinates_equal_by_metres`, `coordinates_order_by_metres`]
- Given -0.0, then it reads back as +0.0. [`coordinate_normalises_negative_zero`]

### R2: A world distance is a finite length, never negative
- Given 2.75 m or 0 m, then it reads back the same. [`distance_keeps_metres`, `zero_is_a_distance`]
- Given -0.5 m, then construction fails with `Negative`. [`distance_rejects_negative_metres`]
- Given NaN, +∞ or -∞, then construction fails with `NotFinite`. [`distance_rejects_non_finite_metres`]
- Given -0.0, then it reads back as +0.0. [`distance_normalises_negative_zero`]
- Distances order by length. [`distances_order_by_metres`]

### R3: A world position is continuous X, Y and physical elevation Z
- Given fractional, negative parts, then each axis keeps its own value. [`position_keeps_each_axis`]
- Two positions are equal only when all three axes are; differing only in Z is a
  different place. [`positions_equal_on_all_axes`, `elevation_alone_makes_a_different_place`]

### R4: Distance is the straight line through 3D space, and always succeeds
- A position is 0 m from itself. [`distance_to_itself_is_zero`]
- (0,0,0) to (3,4,0) is 5 m. [`distance_in_the_horizontal_plane`]
- (0,0,0) to (1,2,2) is 3 m: elevation counts. [`distance_includes_elevation`]
- Across the origin and with fractions: (-1.5,0,0) to (1.5,0,0) is 3 m;
  (-1,-2,-2) to (0,0,0) is 3 m. [`distance_across_negative_coordinates`]
- A to B equals B to A. [`distance_is_symmetric`]
- Between opposite corners of the world limit (about 3.5 × the limit, more than any
  coordinate can hold), the distance is a finite, positive `WorldDistance`.
  [`distance_between_world_extremes_is_finite`]

### R5: Bounds are an axis-aligned box, min inclusive, max exclusive
- min ≤ max on every axis is accepted; min > max on any axis fails with `Inverted`. [`bounds_accept_ordered_corners`, `bounds_reject_inverted_corners`]
- An interior fractional point is contained. [`bounds_contain_an_interior_point`]
- The min corner is contained; a point on a max face is not. [`bounds_min_is_inclusive_max_is_exclusive`]
- A point outside on any single axis is not contained. [`bounds_exclude_points_outside_any_axis`]
- Bounds wholly in negative space behave the same. [`bounds_work_in_negative_space`]
- Zero thickness on an axis contains nothing. [`bounds_of_zero_thickness_contain_nothing`]

## Settled in discussion (2026-12-16)
1. **Half-open bounds** (min in, max out). Adjacent regions and terrain chunks tile with no
   point in two of them and none in neither, matching `floor(x / size)` cell lookup and
   Rust's `a..b`. A zero-thickness box is empty; an inclusive "room" check, if ever
   needed, is a separately named method.
2. **Coordinates and distances are separate types** (Decision 0003). Coordinates are
   bounded by the world limit, so every distance between two positions fits in a
   `WorldDistance` and `distance_to` cannot fail.
3. **The limit is a precision choice.** f64 spacing at the edge is about limit × 2⁻⁵²:
   1e9 m gives about 0.12 µm, which is planet-scale with room to spare. The tests use the
   constant, not the value.
4. **`-0.0` is normalised to `0.0`** in both constructors, so adding `Eq`/`Ord`/`Hash`
   later (through `f64::total_cmp` and `to_bits`) stays consistent with `==`.
5. **`PartialEq`/`PartialOrd` only** for now.
6. **`distance_to` is infallible without `expect` or a public escape hatch**
   (2026-12-17). The calculation lives with the invariant it relies on:
   `WorldDistance::between(a, b)` is `pub(super)` in `world_distance.rs` and builds the
   value directly, since the square root of a finite sum of squares of in-limit
   differences is finite and non-negative. `WorldPosition::distance_to` calls it. No
   constructor that skips validation is visible outside that file. Rejected: a
   `pub(crate)` or `pub(super)` unchecked constructor (lets any caller build an invalid
   value), mapping an impossible `Err` to a default (hides a broken invariant), and
   `expect` (panics).

## Open questions (not tested yet)
- **`Display` and `std::error::Error`** for the three error enums: add when something
  shows an error to a person or propagates it with `?` across error types.
- **`Eq`/`Ord`** for coordinates and distances: sound now that values are finite and
  normalised. Add when something sorts by distance (likely perception, nearest first).
- **Property tests** (`proptest` dev-dependency): symmetry, non-negativity and the
  triangle inequality over random positions.
- **Displacement** (a signed per-axis offset; `position + displacement → position`): the
  third member of the point/vector family, for the slice that moves the player.

## Done when
`cargo test -p game-sim` passes and `cargo clippy -p game-sim --all-targets -- -D warnings`
is clean, with this spec's status set to `green`.
