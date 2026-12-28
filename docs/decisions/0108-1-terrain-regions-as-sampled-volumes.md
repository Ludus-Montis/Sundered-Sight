# Decision 0108-1: Terrain is seen in regions: 16-sample cubes, each a sampled volume

> Superseded in part by Decision 0117-1: the apron is two samples, so a region's volume is 20³.

- **Status:** accepted
- **Date:** 2026-12-27
- **Supersedes:** nothing. It gives the "terrain regions" of Decision 0020-2 their shape, and
  replaces spec 0006's earlier recommendation of 4 m columns.

## Decision
1. **A terrain region is a cube of 16 samples a side, fixed in world space.** At sight's
   0.25 m spacing that is 4 m, and region (0, 0, 0) owns [0, 4) m on each axis. A region is
   named by its (x, y, z) index, which says where it is and nothing more: a place is
   identified by its location (Decision 0086-2). It is a filing box that is never drawn: it
   says which samples travel together, and later (#78) which ones a change rebuilds.
2. **A region carries a sampled volume:** at each sample, a signed distance to the nearest
   surface (negative inside solid; Decision 0005) and, where solid, how it looks (a
   stand-in until 3b.1). It holds its own 16³ samples and an **apron**: one sample on each
   side, copied from its neighbours, 18³ in all. The apron's width is one named constant.
3. **A region draws only the cells, or for Surface Nets the edges, that start at its own
   samples.** With the apron, the cell or edge from its last sample to the next region's
   first is its own, so each region can be drawn from its own update alone, and no seam is
   drawn twice. Surface Nets also reads the low apron's cells to place its vertices; both
   methods need the same 18³ samples. Normals by central differences would need a second
   apron sample.
4. **Finding the surface reads the volume, whatever the method.** `SampledVolume::tops()`
   (in `form`, Decision 0108-3) finds where solid gives way to air going up, between
   samples. A heightfield (3a.6), Surface Nets, marching cubes, dual contouring or a method
   of our own read the same grid; a common interface for them waits for the second one.

## Rationale
The owner doesn't want the look of a block game (Decision 0005): the region is how terrain
is stored and sent, not how it looks, and the surface is drawn where the samples cross
zero, between them (the explainer made for this choice showed it). Cubes, not full-height
columns, because caves are coming and #78's chunks must be bounded on every axis: a column
would become a cube at Step E and change how the client reads it. The apron lets a region
be drawn alone, so the client holds no state across regions (Decision 0095-3).

Prior art, checked: `fast-surface-nets` (Rust) meshes a 16³ chunk from an 18³ padded array
whose border is copied from the neighbours, and skips faces on its positive boundaries so
chunks fit; `godot_voxel` defaults to 16-voxel mesh blocks (32 at most), trading draw calls
against the cost of an edit, and meshes signed distances with Transvoxel; Transvoxel joins
cubic blocks of different detail; No Man's Sky polygonizes voxel terrain (GDC 2017).

## Alternatives
| Option | Reason rejected |
|---|---|
| 4 m columns of full height (spec 0006's first recommendation) | Unbounded vertically; become cubes at Step E, changing how the client reads them |
| One region for all the terrain | The id means nothing; every change resends everything |
| One region per 1 m tile | 80 tiny regions, and every surface stitched across them |
| Cubes without an apron | The client needs its neighbours to close a seam: state across regions in the frontend |
| Solid or air per sample | Tops snap to samples: the block look |
| Tops found in `host`, sent instead of volumes | Caves and full meshing (#58) need the volume |

## Premortem
Six months on, this has failed. Why?
- **A top on a shared boundary is drawn twice, or not at all.** *Warning sign:* doubled or
  missing tiles at z = 0. Spec 0006's `a_top_on_a_region_boundary_is_found_once` guards it.
- **Regions of only air or rock are sent for nothing.** *Warning sign:* uniform regions in
  updates with no tops. Then sight skips a region with no surface.
- **#78 picks another size** (32, for fewer draw calls). *Accepted:* the size is one constant
  and changes no API, though every region index changes with it.
- **The 3a.6 heightfield must merge stacked cubes for one column.** *Accepted:* it is
  throwaway until #58, whose mesher works region by region.
- **Updates grow large.** A region is 18³ samples, about 58 KB; the room is 18 regions.
  *Warning sign:* allocation or frame time rising in the spike. Decisions 0108-2 (only
  what changed is sent) and 0108-4 (seen only when it changes) answer it.
- **A sample can't say "unseen".** *Warning sign:* slice 4's limited sight. Then the sample
  becomes an enum.
- **One look per sample stair-steps colours** at material edges, 0.25 m at a time (#105).
- **The apron duplicates samples,** which two regions could disagree on after a change.
  *Warning sign:* seams after Step E's first change.
- **Normals or Transvoxel need a wider apron.** *Accepted:* widening it costs update size,
  not API.
- **Thin features and sharp edges can't be shown** at 0.25 m: a representation limit, not a
  region one, captured as #105.

## Consequences
- `form` holds `RegionIndex`, `SampledVolume`, `VolumeSample`, `Top` and the constants.
- Sight reports every region covering the terrain (Decision 0108-4).
- Spec 0003's adapter (`terrain_view/`) goes; the client draws tops (spec 0006, 3a.4).
