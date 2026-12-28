# Decision 0108-4: Sensing is bounded by reach and change, and sight reads terrain in bulk when it changes

- **Status:** accepted
- **Date:** 2026-12-27
- **Supersedes:** in part, Decision 0086-1 (the world's read-only reports gain its terrain)

## Decision
1. **The rule: each tick's sensing is bounded by reach and change, never by the size of the
   world.** A sense reads only what it can reach and only what changed or newly came
   within reach. Big changes are spread across ticks, nearest first, and frames never wait
   on the senses (#107). The full game area will be large; the room is a test case, not a
   limit.
2. **Terrain is seen at the first look, and again only when it changes.** `game-sim` reports
   a `TerrainRevision`, raised by each change; each `Sight` remembers the revision it last
   reported and resamples only when it has moved. Step E adds changes as world occurrences
   with their bounds (#106), so only changed regions are resampled; the revision stays, to
   catch what a sense missed. Sight covers the terrain's extent grown by one sample on its
   low side: a face on the extent's low edge lies in the cell or edge that starts at the air
   sample below it, which the region below owns (Decision 0108-1), so without the growth
   no region would draw it. A 3D mock-up of these decisions found it at the room's outer
   walls at x = 0 and y = 0.
3. **Sight reads terrain in bulk:** `Terrain::read_block(bounds, &mut buffer)` replaces the
   buffer's contents with the terrain's own samples in the bounds, in order (z fastest),
   in world units, so storage stays private (Decision 0005). Reading a region is 18 × 18
   range scans of 18 samples, with no lookup per sample, into a buffer sight reuses.
   `World::terrain`, `Terrain::spacing`, `extent` and `revision` complete what sight reads.
4. **Sight samples at 0.25 m,** the terrain's own spacing in 3a. Terrain stored at another
   spacing isn't seen until acuity brings resampling (slice 4).
5. **`World::fill`** changes the world's terrain until Step E's digging and deposition, so
   that seeing a change is tested now (`THROWAWAY until Step E`).

## Rationale
The owner wants play never to be slow or choppy because of sensing, for sight and for every
other sense, and doesn't want the design held back by the size of today's room. Reading
every region every tick would copy about 1 MB a tick to say nothing new; point queries would
make about 8 map lookups per sample. A revision is state, so a sense that didn't run on the
tick of a change still sees it; an event alone would be missed by a mind thinking at its own
pace (Decision 0021-2), an actor made later, or a loaded save. Dense storage won't hold a
large world at all: that is #78's, which now carries the scale requirements.

## Alternatives
| Option | Reason rejected |
|---|---|
| Terrain seen every tick, like creatures | Copies everything every tick to repeat what hasn't changed |
| Seen once a second | Still copies what hasn't changed, and a change arrives late |
| Seen once, hard-coded | Breaks at Step E |
| Point queries (`distance_at` per sample) | About 8 map lookups per sample; doesn't scale |
| Sampling at any spacing, with a fast path when aligned | Two code paths before a slice needs the second |
| Events only, no revision | A sense that didn't run that tick misses the change for good |
| `World::terrain_mut()` | Lets callers change terrain around the world's rules |

## Premortem
Six months on, this has failed. Why?
- **Growing the low side sends regions of almost only air:** 14 of the room's 32.
  *Warning sign:* updates that grow with the terrain's bounding box, not its surface. Then
  sight skips a region with no surface (Decision 0108-1). Growing `covering` itself instead
  would move sight's rule into `form`, where tops don't need it.
- **What's in view changes without the terrain changing** (slice 4). *Accepted:* the rule
  becomes "changed or newly in view", inside sight.
- **One revision for the world:** at Step E a dig every tick resamples every region.
  *Warning sign:* digging before #78. Then per-chunk revisions (#78) and change bounds
  (#106).
- **Something missed is never repaired:** forgetting, or a save loaded into an existing
  sight. *Mitigation:* a new `Sight` always takes a full first look.
- **A belief's `when` goes stale** once memory fades, while the character stands in the room.
  *Mitigation:* "still in view" refreshes it without resending the volume.
- **Sight's and storage's spacing are tied** until acuity. *Warning sign:* a second terrain
  spacing.
- **Allocation still follows change:** a fresh `Arc` volume per changed region.
  *Accepted:* about 58 KB per changed region, nothing on a quiet tick.
- **The storage, not the read, is the bottleneck** for a large world. *Warning sign:* a
  world larger than a few rooms. Then #78.
- **The block layout is a contract** whose off-by-one shows as seams. *Guard:* spec 0006's
  block-read and boundary tests.
- **Spreading hides a real slowness,** detail taking 300 ticks to arrive. *Guard:* #107's
  timing check reports how long filling takes.
- **A sense's reach grows with the world** (an explosion heard across the map). Then it reads
  occurrences (#106), bounded by what happened.
- **A creature ends up inside a fill.** *Accepted:* `World::fill` doesn't move creatures, and
  Step E's rules replace it.

## Consequences
- `game-sim` gains `World::terrain`, `World::fill`, `Terrain::spacing`, `extent`, `revision`
  and `read_block`, `TerrainRevision`, `TerrainSample` and `TerrainError::OffGrid`;
  `quantities` gains `SurfaceDistance`.
- `Sight` holds the last revision it reported, and its read buffer.
- #107 builds the spreading and the timing check; #106 the change bounds; #78 the scale.
