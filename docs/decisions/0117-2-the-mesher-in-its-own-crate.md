# Decision 0117-2: The mesher lives in its own headless crate, `surface`

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** nothing. It places Decision 0117-1's mesher, after the spike that spec
  0006's 3a.6 settled point 5 set up.

## Decision
1. **Terrain is meshed in `crates/surface`, a headless crate** with the strict rules of
   Decision 0080: no panics, no indexing, small functions, mutation testing. It turns a
   `form::SampledVolume` into a plain, engine-free `Surface`: points, normals, a look a
   quad, and indices.
2. **The client only copies a `Surface` into its engine's mesh,** in
   `bevy_client::terrain_mesh`. Any other frontend (#114, #111's editor) reuses the same
   surface.
3. **A region with no surface stops after one scan of its samples,** allocating nothing.
   `form` gives a volume's samples as a slice (`SampledVolume::samples`) for that scan, and
   by index (`SampledVolume::get`) for the walk.
4. **Its speed is watched by benchmark, not by CI.** `bevy-client`'s `mesh` benchmark
   (end to end) and `surface`'s own (meshing alone) are run by hand on one machine when
   either changes, and the PR reports them. The budget: under 1 ms a region for the
   gyroid, the worst case.

## Rationale
Speed was the owner's first concern, so the same Dual Contouring was built twice, by two
agents in parallel, against the same benchmark terrain (`crates/mesh-cases`) and the same
checks (spec 0006, M1):
- **A,** in the client, writing Bevy's buffers directly and tuned for speed (#120);
- **C,** in its own crate, copied into Bevy (#121).

Both passed every check. On the owner's machine, per region, from sampled volume to Bevy
mesh:

| | A | C | C with the early exit (#122) |
|---|---|---|---|
| Room | 231 µs | 56 µs | 55 µs |
| Hills | 266 µs | 72 µs | 69 µs |
| Gyroid | 510 µs | 274 µs | 254 µs |
| Air | 9.2 µs | 33.7 µs | 2.7 µs |
| Solid | 9.5 µs | 33.4 µs | 2.7 µs |

C was faster wherever there is a surface. The cost was the algorithm's bookkeeping, not
where the code lives:
- A computes the gradient at both ends of every crossed edge, where C computes it once per
  cell corner;
- A makes extra passes before meshing;
- the headless rules didn't slow C down;
- the copy into Bevy is a small part of the time.

A won only on empty regions, by stopping early, and C now does the same. A rerun of C
matched the first run within 3%.

## Alternatives
| Option | Reason rejected |
|---|---|
| A: the mesher in the client, writing Bevy's buffers | Slower on every surface; tested only where Bevy builds; every other frontend would rewrite it |
| The mesher in `form` | `form` would grow into a geometry library as #118's refinements arrive; its own crate keeps it contained and its benchmarks and mutants scoped |
| A benchmark gate in CI | Shared runners are too noisy to gate on; numbers from one machine, by hand, are comparable |

## Premortem
Six months on, this has failed. Why?
- **The copy into Bevy grows** as colours or attributes are added. *Warning sign:* the
  end-to-end benchmark drifts away from `surface`'s own. *Guard:* keep both benchmarks,
  and compare them when either changes.
- **The headless rules tempt slower code** in the hot loop (`Option` chains, extra copies).
  *Warning sign:* the gyroid's time a region rises in a PR that changes only `surface`.
  *Guard:* the PR reports both benchmarks.
- **The benchmark terrain stops being representative.** *Warning sign:* real content
  meshes slower than the gyroid's bound. *Then:* add it to `mesh-cases` as a case.
- **One machine's numbers mislead.** *Warning sign:* a rerun disagrees by more than about
  20%. The gaps here (1.8 to 12 times) were far wider than the runs' spread (under 3%).
