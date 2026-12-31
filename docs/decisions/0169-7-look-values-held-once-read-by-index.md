# Decision 0169-7: A look's values are held once, and each face reads them by index

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part spec 0130's 3b.3c settled point 2 (#169's fix 9, structural)

## Decision
1. **Each look's values are held once** (owner, 2026-12-31, choice A), in the client's
   `LookValues`: one entry per different set of values, shared by every surface, by index.
   Index 0 is a look of nothing shown, every value at the middle of its scale, so the buffer
   the shader reads is never empty.
2. **Each vertex carries only its look's index,** as `UV_0`'s first value, in place of the
   four values in `UV_0` and `UV_1`. Bevy's own vertex shader carries the channel (#163). An
   `f32` holds an index exactly below 2^24.
3. **The surface's material reads them from a storage buffer:** `SurfacePattern` holds the
   tuning as one uniform (`PatternTuning`, binding 100) and every look's values as a
   `ShaderBuffer` (binding 101). The shader rounds the index and reads that look's
   `LookValues`, the last if the index runs past the end.
4. **New looks are uploaded as they are first drawn:** `upload_looks`, after `draw`, appends
   their values to the buffer. Bevy's `ShaderBuffer` grows without the material being made
   again.
5. **A property's slot lives in one place,** `pattern.rs`'s `slot`, and a test checks the
   shader's `LookValues` names the properties in that order. A fifth property widens
   `Values` and `LookValues` by one, never the vertex.

## Rationale
The audit (#169) found four values copied onto every vertex in two full UV channels, so a
fifth property (#167) had nowhere to go, and objects and bodies drawn with the pattern would
need channels of their own. Held once a look and read by index, the values grow with the
properties, the vertex shrinks from 16 bytes to 8, and any mesh that carries an index can be
drawn with the same material.

## Alternatives
| Option | Reason rejected |
|---|---|
| B: a data texture, a row a look | The same idea, with packing and sampling to get right; storage buffers serve the desktop builds |
| C: record the design and build it with #167 | The owner chose to build it now |
| More vertex channels per property | Each property widens every vertex of every surface |

## Premortem
Six months on, this has failed. Why?
- **The buffer and the shader drift apart,** and faces draw with wrong values. *Warning
  sign:* surfaces drawn at the middle of every scale. *Then:* the layout test in
  `pattern.tests.rs` catches a reordering; a type change needs the same care.
- **A web build arrives:** WebGL2 has no storage buffers. *Warning sign:* a wasm target in
  the release workflow. *Then:* option B, a data texture, behind the same `LookValues`.
- **Looks only grow:** one is never dropped, 16 bytes each. *Warning sign:* thousands of
  looks in a long session. *Then:* compact the table when regions are unloaded.
- **A late upload:** a face drawn the frame its look is new could read past the buffer's
  end. *Warning sign:* a flicker on a newly seen surface. *Bounded:* the shader reads the
  last look instead, and `upload_looks` runs in the same frame, before rendering.

## Consequences
- `bevy-client`:
  - `LookValues` and `Values` (`pattern.rs`);
  - `terrain_mesh(volume, &mut LookValues)`, one UV channel;
  - `SurfacePattern { tuning, looks }` and `PatternTuning`, with `surface_material(tuning, looks)`;
  - `upload_looks`;
  - the shader's `LookValues` and its storage binding;
  - the tuning example, the mesh benchmark and the tests move with them.
