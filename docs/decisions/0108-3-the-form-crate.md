# Decision 0108-3: The form of things is shared data in a `form` crate

- **Status:** accepted
- **Date:** 2026-12-27
- **Supersedes:** in part, Decision 0095-2 (its crate table: `observation` and `view` depend
  only on `quantities`) and Decision 0020-1 (its crate table)

> Superseded in part by Decision 0110-1: the stand-in `Look`, `Top` and `tops()` go, and `form` holds `Feature` and a volume's palette.

## Decision
A small headless crate, `form`, holds the shapes of things and what is seen of them, as
plain data and pure functions: `RegionIndex`, `SampledVolume` and its `VolumeSample`,
`Top`, `PlaceForm`, the stand-in `Look` (until 3b.1), the region and apron constants, and
`SampledVolume::tops()`.

| Crate | Depends on (headless crates) |
|---|---|
| `form` | `quantities` |
| `observation`, `view` | `quantities`, `form` |
| `senses` | `quantities`, `observation`, `form`, `game-sim` |
| `perception` | `quantities`, `observation`, `view`, `form` |
| `api` | `quantities`, `view` |
| `host` | every headless crate |
| the client | `quantities`, `view`, `api`, `form` |

- **One definition, no copies:** a volume made by sight passes to perception and out in an
  update behind one `Arc`.
- **Top-finding is shared:** every frontend calls `tops()`, tested under Decision 0080's
  rules; the frontend decides only how to draw tops.
- **Only shapes and what is seen of them** belong in `form`. Anything else goes in
  `quantities` or its own crate.

## Rationale
`observation` and `view` both need these types, and neither may depend on the other
(Decision 0095-2). `quantities` holds units and spatial types; a look and a place's form are
neither. Separate types per layer would double each one and copy each volume. Putting
top-finding beside the volume gives a later Fyrox client the same geometry, and tests it in
cloud sessions.

## Alternatives
| Option | Reason rejected |
|---|---|
| All in `quantities` | A look and a place's form aren't quantities |
| Separate types in `observation` and `view`, converted by perception | Doubles each type and copies each volume |
| Top-finding in the client | Every frontend rewrites it, under looser rules, untested in cloud sessions |
| Top-finding in `host` | The client would get tops, not volumes; see Decision 0108-1 |

## Premortem
Six months on, this has failed. Why?
- **It became a grab-bag** of whatever both sides share. *Warning sign:* a type that isn't
  the form of something (an id, a time, a feature).
- **Appearance outgrows it:** 3b.1's appearance as data (Decision 0021-3) may not belong
  beside shape. *Accepted:* the stand-in look is throwaway and moves then.
- **Evidence and belief need different volumes:** a believed volume with "unknown" or
  confidence per sample (slice 4). *Warning sign:* a field sight never fills. Then
  perception gets its own type.
- **The strict lints fight geometry code.** *Warning sign:* a crop of
  `#[expect(clippy::indexing_slicing)]`. #58's full mesher may then live in the client while
  `form` keeps tops.
- **Tops are the wrong level for some frontend.** *Warning sign:* a client re-filtering
  `tops()` heavily.
- **The tooling costs more than the crate.** *Accepted:* mechanical, and the agent's part.

## Consequences
- `crates/form` is a headless crate under Decision 0080's rules, with a CI area, the size
  check, mutation testing, pre-commit and session builds.
- `ci/crate_boundaries.py` gains `form`, and the table above.
- `CLAUDE.md` lists `form`.
