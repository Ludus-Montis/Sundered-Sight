# Decision 0110-1: Terrain sensing is apart from sight, and a sample is a distance and a palette entry

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** in part, Decision 0108-3 (`form` holds the stand-in `Look` and `tops()`:
  both go, and `form` gains `Feature` and the palette) and Decision 0021-1 (its consequence
  that `observation` holds `Feature`: `observation` re-exports it from `form`). It settles
  #110.

## Decision
1. **A sense-neutral region watcher** in `senses` owns what any sense of terrain shape
   needs: the revision last reported (Decision 0108-4), the reused read buffer, the regions
   covering the extent grown by one sample on its low side, and reading each one. Each
   sense gives it only what is its own: its reach and resolution (still the whole terrain
   at its own spacing for sight, until slice 4), and what one terrain sample becomes. A
   second terrain sense, such as echolocation, uses the watcher; it doesn't copy it.
2. **A sample is a distance and an index into its volume's palette.** `form::VolumeSample`
   is `{ distance, seen: SeenIndex }`. A `form::Palette` lists the distinct feature sets
   a sense made out in that volume. Entry 0 is always "nothing made out", and equal sets
   share one entry, so lookalikes share an index by construction. A sample stays `Copy` and
   small, and any feature kind fits with no change to the sample.
3. **Solidity comes from the distance alone,** never from whether features were made out.
   A region sensed with no features (by echolocation, or in the dark) still has its shape.
4. **Sight's distance is where a surface appears, not proof of solid matter** (owner,
   2026-12-28). Nothing changes in behaviour now, as sight sees the truth's surfaces.
   Touch (3b.2) is what reports that something is there and hard. Illusions wait for #30
   and #31.
5. **`Feature` moves to `form`,** next to the palette that holds it, and `observation`
   re-exports it, so presences and places share one feature type. `form`'s rule stands:
   shapes, and what is seen of them.
6. **The stand-in `Look` goes, and `tops()` and `Top` go with it.** Nothing has called
   `tops()` since 3a.6's mesher. The mesher gives each quad the `SeenIndex` of its edge's
   solid end, and the client colours it from that region's palette.

## Rationale
#110 found that sight's terrain code mixed what every terrain sense needs with what only
sight needs, and that "no look" meant both "air" and "nothing seen". A palette keeps a
region's 8,000 samples small and `Copy` while carrying any set of features, so a new
feature kind changes no sample. One shared entry per distinct set makes lookalikes equal by
construction (owner, 2026-12-28). Separating solidity from features is what lets a sense
see shape without colour.

## Alternatives
| Option | Reason rejected |
|---|---|
| A field per visual kind on each sample (`colour: Option<…>`) | Each new kind adds a field to every sample of every sense; an echolocated volume would carry an always-empty colour |
| A feature list per sample | 8,000 allocations a region on every look, and the sample stops being `Copy` |
| `Feature` stays in `observation`, the palette generic over it | `form` would need a type parameter on every volume for one type; `observation` already depends on `form` |
| Keep `tops()` | No caller since the mesher; keeping it means keeping it right |

## Premortem
Six months on, this has failed. Why?
- **Indices are mixed across regions:** index 2 means something different in two regions.
  *Warning sign:* colours swap at a region seam. *Guard:* a test with two regions whose
  palettes list the same features in different orders.
- **Palette lookups slow the mesher's hot loop.** *Warning sign:* `surface`'s gyroid
  benchmark rises. *Guard:* the mesher copies the index only; the client converts a colour
  once per palette entry, not once per quad.
- **Near-identical feature sets fill a palette** once slice 4 varies features with light
  and distance. *Warning sign:* a region's palette past about 50 entries. *Then:* band
  before building the palette.
- **The watcher's parameters are guessed before a second sense exists** (#110's premortem).
  *Accepted:* sight drives them now; slice 4's acuity revisits reach and resolution.
- **A second terrain sense copies the watcher's state instead of using it.** *Warning
  sign:* a second struct holding a terrain revision. *Guard:* the watcher's doc, and review.
