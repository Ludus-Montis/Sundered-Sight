# Decision 0109-1: Content is JSON5 files, read by `game` when the game starts

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** Decision 0021-3 in part: its table "built in code for now" is loaded from
  content files from 3b.1 on, with no `content` crate. Its ids, labels and shared
  appearances stand. It settles #109's kind 3 (content).

> Superseded in part by Decision 0109-3: the files sit in a pack's folder under `content/`, named by its manifest.

## Decision
1. **Content lives in `content/` at the repository's root, as JSON5:** materials and
   appearances (`materials.json5`), and the room with the character's place and body
   (`room.json5`). JSON5 is JSON with comments, trailing commas and unquoted keys, so plain
   JSON is valid too, and later authoring tools (#111) can write plain JSON. It is read
   with the `json5` crate through serde.
2. **`game` reads and checks it when the game starts.** It turns the files into the
   simulation's own types through their validated constructors, so `game-sim` never
   depends on serde or on a file format. A bad file stops the game before it starts,
   naming the file and what is wrong: one it can't read, one it can't parse, or a value
   or reference that isn't valid (an unknown material, a duplicate label, a colour that
   isn't `"#rrggbb"`, a hardness off the scale, a fill with no volume).
3. **Where it is found:** a folder given with `--content <dir>`; else `content/` beside the
   executable; else `content/` in the working directory, so `cargo run -p sundered-sight`
   from the repository works.
4. **Releases ship it.** Each playable zip holds `content/` beside the binary. Content is
   not a build input of the binary, so a change to it re-packages the zips and never
   rebuilds the binary (Decision 0004, `ci/release/build_key.py`). It is a change to the
   game, so a PR that touches it builds the zips to play.
5. **Engine settings stay code** (#109's kind 2), and presentation stays the client's
   (kind 4).

## Rationale
The owner wants the game tuned without rebuilding it (#109). Reading at start gives
edit-and-relaunch tuning. The JSON family is universal (owner, 2026-12-28), and JSON5 adds
the comments that hand-written content needs. Converting at `game`, the composition root,
keeps the simulation free of file formats, and builds content through the same validated
constructors that tests use.

## Alternatives
| Option | Reason rejected |
|---|---|
| A table built in code (Decision 0021-3 as written) | Every tweak is a rebuild; the room and body were already marked to move |
| TOML | Taplo already checks it, but nesting gets clumsy for slice 4's creatures; the owner preferred the JSON family |
| JSONC, or plain JSON | JSONC keeps keys quoted; plain JSON has no comments |
| RON | Natural for Rust, but nothing in the repository checks it, and it is less familiar |
| Built into the binary (`include_str!`) | Every tweak is a rebuild again |
| A compact binary format | Content is a few kilobytes; a packed form can be generated later if size ever matters (#78) |

## Premortem
Six months on, this has failed. Why?
- **A release ships without its content, or with stale content.** *Warning sign:* a zip
  that won't start, or plays the old room. *Guard:* `package.py` puts `content/` in every
  zip from the same commit, and its tests check that it is there.
- **The working directory decides what loads.** *Warning sign:* it runs from `cargo run`
  but not from the zip, or the reverse. *Guard:* the order in point 3, tested.
- **Mistakes show only at launch.** *Warning sign:* a typo found by playing. *Guard:*
  `game`'s tests load the repository's `content/`, so CI fails first.
- **Nothing formats the files, so they drift.** *Warning sign:* diffs full of
  re-indentation. *Then:* a formatter that reads JSON5 (prettier) in pre-commit.
- **The `json5` crate falls behind.** *Warning sign:* an unanswered bug, or no release in a
  year. *Then:* JSONC through `jsonc-parser`; the files only lose unquoted keys.
- **Content formats multiply** (#109's premortem). *Warning sign:* a second format.
  *Guard:* this Decision.
