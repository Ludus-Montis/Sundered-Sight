# Decision 0184-8: Terrain collides as meshes from the mesher, behind an API that takes volumes

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (takes up #88 and #51 in part)

## Decision
1. **`physics` is given the terrain as sampled volumes,** region by region (Decisions 0110-1,
   0108-3): never a mesh or any shape of Rapier's. What it builds from them is its own
   business. This is the common API (owner, 2026-12-31): A now, C possible later, nothing
   outside `physics` changing.
2. **Now (A): each region near a body becomes a Rapier triangle mesh,** from the same Dual
   Contouring mesher that draws it (`surface`, Decision 0117-1), so what is drawn is what the
   limbs collide with. A region's mesh is rebuilt when its terrain changes, only that region
   (#78), spread over ticks if large (#107).
3. **Later, if needed (C): contacts answered from the distance field itself** (#88), behind
   the same calls. Measured against A on the dungeon before it replaces anything.
4. **4.1's capsule keeps the simulation's own terrain queries** (Decision 0157-2); a test holds
   its footing and the meshes within a tolerance on every surface of the dungeon.
5. **4.3 measures the cost in the dungeon** before anything is built on it (Decision 0157-2's
   premortem), with Rapier's handling of a mesh's internal edges on and region seams welded.

## Rationale
One mesher for drawing and colliding keeps sight and touch of the same surface in agreement.
Handing `physics` volumes, not meshes, keeps the choice of how to collide inside the crate
that adapts the engine (Decision 0184-2), so the exact distance-field contact of #88 stays open.

## Alternatives
| Option | Reason rejected |
|---|---|
| B: Rapier's voxel shape from the samples | Blocky: 25 cm cubes against smooth drawn ground, so feet rest visibly above or inside it |
| C now: our own contacts against the distance field | Writing a contact step inside the engine's boundary before 4.3 shows anything; kept open by point 1 |

## Premortem
Six months on, this has failed. Why?
- **Too costly.** *Warning sign:* 4.3's dungeon measurement well above Decision 0184-4's spike.
  *Guard:* point 5; meshes only for regions near bodies.
- **Feet catch on triangle edges.** *Warning sign:* feet stutter crossing flat ground.
  *Guard:* point 5's internal edges and welded seams.
- **The capsule and the limbs disagree about the ground.** *Warning sign:* the capsule a
  centimetre above or below where the feet rest. *Guard:* point 4's test.
- **Rebuilds stall a tick.** *Warning sign:* a hitch when terrain changes. *Guard:* point 2.

## Consequences
- 4.3's `physics` takes regions' sampled volumes and depends on `surface`.
