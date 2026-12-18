# Decision 0005: Terrain is a density grid, interpolated into smooth surfaces

- **Status:** accepted
- **Date:** 2026-12-17

## Decision
Terrain truth is a 3D grid of density samples behind the simulation-owned `Terrain` type.
Each sample holds a signed distance to the nearest surface (negative or zero inside solid
ground, positive in empty space) and, where solid, a material. The simulation reads the
terrain by **interpolating** between samples, so surfaces sit at continuous elevations and
slopes are real slopes, not steps. A position is solid where the interpolated density is
zero or below. Materials are never blended: a solid position reports the material of a
nearby solid sample.

The grid spacing is a property of each `Terrain`, chosen at construction. It sets how much
detail the terrain can hold (how sharp a corner can be), not how blocky it looks.

Storage stays private: no caller sees grid indices, samples or chunks. Callers ask in world
units (`fill` a `WorldBounds`, `sample` a `WorldPosition`, list the surfaces at an X/Y).

## Rationale
The owner wants terrain without block-game resolution, while keeping full volumetric
change (handover §6): caves, overhangs, excavation and deposition. Block voxels give
stepped truth: standing height, collision and digging would all snap to cells, however the
renderer smoothed them. A density grid keeps the volume and gives smooth surfaces. It's the
approach of smooth-voxel games (digging subtracts a shape: a sphere leaves a round crater).

A density grid is a sampled signed-distance field, so it sits between block voxels and a
pure SDF. Because the interface is in world units, a different backend replaces only the
inside of `Terrain`, and the acceptance tests check it unchanged.

"Solid at zero" keeps the seam between two fills that share a face solid: both report
zero there, and treating zero as empty would open a gap a grid spacing thick.

## Alternatives
| Option | Reason rejected |
|---|---|
| Block voxels: each cell wholly one material or empty | Stepped surfaces and collision; the block-game look the owner wants to avoid |
| Pure analytic SDF: shapes combined by formula | Every edit adds a shape, so sampling slows over time, and free-form editing is hard. Revisit if a backend needs it |
| Smoothing only in the renderer | The simulation (standing, collision, digging) would still be stepped underneath |

## Consequences
- Fills are accurate to within one grid spacing at their edges and corners (corners come
  out slightly rounded at grid scale). Flat faces away from edges land exactly where they
  were placed, between grid points or on them.
- Material boundaries inside the ground are accurate to within half a grid spacing.
- Surfaces carry a slope (the density gradient), so surface cover can later depend on which
  way a surface faces: grass on ground facing up, bare soil on steep sides.
- Region-wide surface extraction (meshes for rendering, walls for perception) is separate
  work for presentation and Step F.
