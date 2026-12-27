---
status: green
---

# Spec 0002: The terrain interface

Handover Step D. The simulation's first terrain: a volume you can fill with materials,
sample at any position, and ask for the ground at any X/Y. Built on spec 0001's spatial
types and Decision 0005 (a density grid, interpolated into smooth surfaces).

**Unlocks:** the playable slice (the Bevy spike draws a `Terrain`'s top surfaces), then
Step E (excavation and deposition as rules, chunking).

## Who writes what
The agent drafts this spec and the tests in `crates/game-sim/tests/terrain.rs` (plus one
in `spatial.rs`). The owner writes the production code. Proposals are welcome either way.

## Public API the tests assume
Everything under `game_sim::terrain`, unless noted:

| Item | Shape |
|---|---|
| `Terrain` | No derives required. Private storage |
| `Terrain::new(spacing: WorldDistance) -> Result<Terrain, TerrainError>` | Grid spacing; zero, or too fine for the world, is rejected |
| `TerrainError` | `Debug`, `PartialEq`; variants `ZeroSpacing`, `TooFine` |
| `Terrain::fill(&mut self, WorldBounds, Material)` | Makes the region solid with that material |
| `Terrain::sample(&self, WorldPosition) -> Option<Material>` | The material there, or `None` for empty space |
| `Terrain::surfaces_at(&self, x: WorldCoordinate, y: WorldCoordinate) -> Vec<Surface>` | Every upward-facing top at that X/Y, highest first |
| `Material` | `Copy`, `Debug`, `PartialEq`; variants `Soil`, `Rock` |
| `Surface` | `Debug`, `PartialEq`; `pub elevation: WorldCoordinate`, `pub material: Material` |
| `game_sim::spatial::WorldBounds::min(self)` / `max(self) -> WorldPosition` | The corners, for `fill` to read |

## Requirements and acceptance criteria
Each line is one test in `terrain.rs` (names in brackets). Fills span x and y from -5 m to
5 m and the checks stay near x = y = 0, away from a fill's sides, where corners round off
(Decision 0005).

### R1: Terrain has a usable grid spacing, and starts empty
- A spacing of zero fails with `ZeroSpacing`. [`terrain_rejects_zero_spacing`]
- A spacing so fine that grid indices at the edge of the world would overflow `i64`
  (below about 1e-10 m) fails with `TooFine`; 1e-12 m is rejected, 1e-6 m accepted.
  [`terrain_rejects_spacing_too_fine_for_the_world`]
- A new terrain is empty everywhere and has no surfaces. [`new_terrain_is_empty`]

### R2: Filling a region makes it solid; everywhere else stays empty
- Points inside a fill report its material. [`filled_space_is_solid`]
- Points above, below and beside it are empty. [`space_outside_a_fill_is_empty`]
- The same holds wholly in negative space. [`sampling_works_in_negative_space`]
- A fill of zero thickness holds nothing, as with `WorldBounds::contains`, so it is refused
  with `TerrainError::NoVolume` and changes nothing (spec 0006, 3a.4; owner, 2026-12-27: a
  flat fill is a mistake in what was written, not a no-op to pass over).
  [`a_fill_of_zero_thickness_is_refused`]

### R3: Terrain is smooth: faces between grid points stay where they were placed
- With 1 m spacing and a top at 2.25 m, 2.2 m is solid and 2.3 m is empty: the top is
  not snapped to a grid point. [`a_top_between_grid_points_is_not_snapped_to_the_grid`]
- The same for a side at x = 4.25 m. [`a_side_between_grid_points_is_not_snapped_to_the_grid`]

### R4: Materials stack vertically; a later fill replaces the material it covers
- Soil filled on top of rock: rock below, soil above. [`materials_stack_vertically`]
- Soil filled inside rock: soil there, rock above and below.
  [`a_later_fill_replaces_the_material_it_covers`]

### R5: The surfaces at an X/Y are every upward-facing top there, highest first
- Flat ground from 0 to 2 m has one surface, at 2 m. [`flat_ground_has_one_surface_at_its_top`]
- A top at 2.25 m is reported at exactly 2.25 m, on a grid column and between columns.
  [`a_top_between_grid_points_is_reported_exactly`]
- With 0.25 m spacing, a top at 1.125 m is reported exactly. [`finer_spacing_places_tops_as_exactly`]
- The surface's material is the material at the top. [`the_top_material_names_the_surface`]
- Where two fills meet face to face, the seam is solid and not a surface.
  [`a_seam_between_fills_is_not_a_surface`]
- Ground with a slab above it (a cave, or an overhang): both tops, highest first; the slab's
  underside is not listed. [`stacked_surfaces_are_listed_highest_first`]
- A column beside every fill has no surfaces. [`columns_beside_a_fill_have_no_surfaces`]
- The same holds in negative space. [`surfaces_work_in_negative_space`]

### R6: Bounds report their corners (in `spatial.rs`)
- `min()` and `max()` return the corners given to `new`. [`bounds_report_their_corners`]

Storage stays private (the handover's "keep storage details private"): nothing in the API
names a grid index, sample or chunk. That's a review check, not a test.

## Settled in discussion (2026-12-17)
1. **A density grid, interpolated** (Decision 0005), not block voxels or a pure SDF.
2. **Build by filling world-space regions**: `fill(WorldBounds, Material)` is how tests,
   and later world generation, make terrain. It also suits deposition in Step E.
3. **Spacing per terrain**, a `WorldDistance` above zero. It sets detail, not blockiness.
   (2026-12-18) The owner added a lower bound: spacing too fine for grid indices to
   reach the world's edge is rejected with `TooFine`, so indices never saturate.
4. **`Option<Material>`** for a sample (`None` is empty space), and a `Material` enum with
   only what the tests need: `Soil`, `Rock`.
5. **Surfaces are upward-facing tops**: where something can stand. Ceilings and walls
   across a region are surface extraction, for the playable slice and Step F.
6. **A later fill replaces material** where it is solid; it never removes anything
   (removal is excavation, Step E).
7. **The playable slice comes next**, written by the agent: the Bevy spike draws a small
   `Terrain`'s top surfaces through a throwaway adapter, replaced by the API in Step F.

## Implementation notes (not requirements)
How the tests are met is the owner's choice; this is what the agent's throwaway check used
(deleted afterwards):
- Store, per grid point, a signed distance to the filled boxes and a material, in a
  `BTreeMap` keyed by integer grid indices (`HashMap` is denied: it isn't deterministic).
  Missing points read as empty, one spacing away.
- `fill`: for each grid point within one spacing of the box, keep the smaller of the
  stored distance and the box's exact signed distance; where that distance is zero or
  below, set the material.
- `sample`: trilinear interpolation of the 8 surrounding points; solid at zero or below;
  the material of the nearest solid one of those points.
- `surfaces_at`: interpolate the four surrounding columns at each grid height, then find
  each step up from solid (≤ 0) to empty (> 0); the crossing is linear between the two.
- Two snags you'll meet: grid indices need `i64` (coordinates reach 1e9 m), and an
  interpolated elevation becomes a `WorldCoordinate` through a fallible constructor in
  another module. Settled: the crossing of terrain inside the world never passes the
  limit (checked over 20,000 random spacings), so `surfaces_at` converts with
  `from_metres(…).ok()?` and has no clamp.

## Open questions (not tested yet)
- **Surface slope or normal**: needed when surface cover depends on facing (grass up, soil
  on the sides). It needs a direction type in `spatial`.
- **Limits on `fill`**: a huge region at fine spacing means a huge number of points.
  Chunking (Step E) is the natural place for a limit.
- **More materials** (sand, ice, metal) and surface cover, as slices need them.

## Done when
`cargo test -p game-sim` passes and `cargo clippy -p game-sim --all-targets -- -D warnings`
is clean, with this spec's status set to `green`.
