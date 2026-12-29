# Decision 0109-3: Content comes in packs, each named by a manifest, its labels namespaced

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** in part, Decision 0109-1 (point 1: the files sit in a pack's folder under
  `content/`, not in `content/` itself) and Decision 0109-2 (point 5: labels are namespaced
  now, not when a second pack arrives).

## Decision
1. **Content comes in packs.** Each pack is a folder under `content/` holding a manifest,
   `pack.json5`, and one file per kind of content, by fixed name: `materials.json5` and
   `room.json5` now; later kinds (`creatures.json5`, …) as they arrive, or a subfolder per
   kind once a kind has many entries. The game's own content is the first pack, in the same
   format, shipped as a folder (as Factorio's `data/base` and RimWorld's `Core` are).
2. **A manifest holds the pack's name and nothing else yet:** `{ name: "sundered_sight" }`.
   The name is the pack's namespace and identity; the folder's name is free. A version,
   dependencies and load order arrive with the saves or the second pack that read them.
3. **A label's full name is `pack:label`:** `sundered_sight:chalk`, one colon, as Minecraft
   writes `minecraft:stone`, and never to be read as a Rust path. Inside a pack's files a
   bare label (`"chalk"`) means the pack's own entry; another pack's is written in full. An
   entry's own label is bare: it may not contain `:`.
4. **Names are unique at every level:** a label once within a pack's section (Decision
   0109-2's labelled pairs), and a pack's name once among the packs. Either repeat is refused,
   naming what was repeated and where.
5. **Pack names and labels follow one rule** (owner, 2026-12-29): lower-case words of
   letters and digits joined by single underscores, starting with a letter: `light_stone`,
   `sundered_sight`, `pack_2`. No `-`, no leading or trailing `_`, no `__`, and no `_`
   alone, which describes nothing.
6. **Loading** reads every folder under `content/` that has a `pack.json5`, in folder-name
   order, so the same content gives the same ids. Materials from every pack form one table
   under their full names. Exactly one pack gives the room; none or two is refused.
7. **Content stays files, never built into the binary,** unlike frontends, which are code:
   tuning without a rebuild was #109's point (Decision 0109-1).

## Rationale
The owner wants a name to be impossible to repeat within a collection, as games with mods
namespace theirs (owner, 2026-12-29). Shipped games make the base game the first mod in the
same format: Factorio's `data/base` with its `info.json`, RimWorld's `Core` with its
`About.xml`, Minecraft's built-in data pack with its `pack.mcmeta`. A manifest gives the pack
a name that doesn't change when its folder does, and somewhere for versions and dependencies
once saves and a second pack need them. Fixed file names per kind keep the manifest small as
kinds grow (creatures, items).

## Alternatives
| Option | Reason rejected |
|---|---|
| The folder's name is the namespace | Renaming the folder renames every label; nowhere for a version or dependencies without adding a manifest anyway |
| A `collection` field in each file | Two files can disagree, or two packs claim one name file by file |
| A full manifest now (version, files by kind, dependencies) | Fields with no reader yet (no speculative features) |
| Base content built into the binary | Every tweak is a rebuild, and two loading paths |

## Premortem
Six months on, this has failed. Why?
- **Fields nobody reads drift or are filled in wrong.** *Warning sign:* a manifest field with
  no code that reads it. *Guard:* only `name` now; each later field arrives with its reader.
- **The manifest's name and the folder disagree, and people go by the folder.** *Warning
  sign:* a pack folder renamed so it no longer matches. *Accepted:* the manifest's name is the
  identity.
- **Two packs claim one name.** *Guard:* refused, naming both folders.
- **Bare and full labels get mixed up** (a bare label meant for another pack). *Warning sign:*
  a content error "no material sundered_sight:marble" where marble lives elsewhere.
  *Accepted:* the message names the full label it looked for.
- **A second pack wants to change the first's entries** (a mod rebalancing chalk). *Then:*
  overrides and load order, by a new Decision, with that pack.
