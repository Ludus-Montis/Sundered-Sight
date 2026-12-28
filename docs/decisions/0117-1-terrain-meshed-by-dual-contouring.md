# Decision 0117-1: Terrain is meshed whole, by Dual Contouring, from a two-sample apron

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** Decision 0108-1 in part: the apron is two samples, so a region's volume is
  20³, not 18³ (its point 2). Its regions, their size and the rule that a region draws only
  what starts at its own samples (point 3) stand. It also brings #58, the full mesher,
  forward from Step E into 3a.6.

## Decision
1. **The client meshes each region's whole sampled volume, not only its tops,** so caves,
   overhangs and the underside of anything show (spec 0006, 3a.6). No top-surface mesher
   is built.
2. **By uniform Dual Contouring.** Where the surface crosses an edge between two samples,
   the crossing is found by linear interpolation, and the surface's normal there by central
   differences of the samples, interpolated along the edge. Each cell the surface passes
   through gets one vertex, the point that best fits the planes through its crossings: a
   least-squares fit, pulled slightly toward the crossings' mean so a flat face stays put,
   and clamped to the cell. Each crossed edge that starts at the region's own samples gets
   one quad joining the four cells around it, and it takes the look of the edge's solid
   end. Steps, walls and other edges on the sample grid come out sharp, and slopes smooth.
3. **A region's apron is two samples,** 20³ in all, because central differences at the
   apron's first sample read one sample further. The apron's width stays one named constant
   (`form`'s `APRON`).
4. **Faces are flat-shaded, with a look per face:** each quad's vertices are its own, so
   colours don't blend (Decision 0005), and its normal is the face's own.

## Rationale
The owner wants steps and slopes both to show their shape, and caves to be possible
(the mock-up "Room meshes compared": heightfields, columns, Surface Nets and Dual Contouring,
at sight's spacing and half of it). Only Dual Contouring gives sharp steps and smooth slopes
from the same samples. Bringing the full mesher forward means no top-surface mesher is
written to be thrown away, and the cave of any later slice needs no new mesher.

The known limit is accepted for now. Where a sharp edge doesn't sit on the grid (the
mock-up's ramp, where its slope meets its side), the normals near it blend two planes, and
the edge wobbles within a sample. That is uniform Dual Contouring's known weakness on
off-grid planes, and #118 holds its two cures: simplification within a region, and the
exact crossings and normals (Hermite data) from sight.

Prior art: Ju, Losasso, Schaefer and Warren, *Dual Contouring of Hermite Data* (2002), with
octree simplification; Schaefer and Warren, *Dual Marching Cubes* (2004), and Schaefer, Ju
and Warren, *Manifold Dual Contouring* (2007), for its adaptive forms; Lengyel's Transvoxel
(2010) for level of detail by Marching Cubes. Surface Nets (Gibson, 1998) shares its quads,
so the two differ only in where a cell's vertex goes.

## Alternatives
| Option | Reason rejected |
|---|---|
| A heightfield or columns now, the full mesher with Step E (#58 as planned) | Built to be thrown away; no caves until then |
| Surface Nets | Rounds every edge within a sample: the 0.25 m bed is a mound, steps are bevelled |
| Marching Cubes | The same bevels as Surface Nets, about twice the triangles, ambiguous cases |
| Transvoxel now | Level of detail that nothing in 3a needs, and it bevels like Marching Cubes (#118) |
| Octree or adaptive Dual Contouring now | Adaptivity that nothing in 3a needs; #118 |
| Normals from each cell's trilinear field, keeping an 18³ volume | Untried here; a cell's eight samples straddle two planes at every edge, so it is likely noisier |
| Hermite data from sight now | Changes what a sampled volume holds, sight and perception; #118 |

## Premortem
Six months on, this has failed. Why?
- **Vertices fold or spike.** The fit puts a vertex where the mesh crosses itself. *Warning
  sign:* a flipped or spiky face in a still. *Guard:* the pull toward the mean and the clamp
  to the cell, and tests that every vertex stays in its cell.
- **The wobble shows in real content.** *Warning sign:* the first sloped content looks
  rippled in the stills. *Then:* #118's simplification, or Hermite data from sight.
- **The two-sample apron breaks something that assumed one.** *Warning sign:* a seam, or a
  gradient read past a region's samples. *Guard:* `APRON` is the only place the width is
  written, and seam tests check that every edge is used by exactly two faces across regions.
- **Tests turn brittle.** *Warning sign:* a test pinned to coordinates breaks on a harmless
  change. *Guard:* tests check properties: the surface is closed, faces lie on the planes
  they should, a known corner comes out within tolerance, every vertex stays in its cell.
- **It costs too much.** About three times a heightfield's triangles, plus a 3×3 solve per
  surface cell. *Warning sign:* a region's rebuild shows in the frame time. *Then:* #118's
  simplification. Rebuilding only when a region changes keeps it off the per-frame path.
