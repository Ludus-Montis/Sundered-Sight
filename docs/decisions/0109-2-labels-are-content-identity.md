# Decision 0109-2: A content entry is known by its label; its number lasts one run

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** none. It settles how Decision 0021-3's material ids, and every later
  content table's, are kept stable across runs.

> Superseded in part by Decision 0109-3: labels are namespaced by pack now (`sundered_sight::chalk`).

## Decision
1. **A label is a content entry's identity:** `chalk`, `grey-stone`, and later creature
   kinds and grounds. Content refers to other entries by label, and so does anything stored
   across runs.
2. **A numeric id lasts one run.** A table numbers its entries densely when it is built
   (`MaterialId`, `AppearanceId`, in label order), so the simulation stores and looks them
   up cheaply. A number never leaves the process: it isn't saved, sent to a frontend or
   written to a file.
3. **When saves arrive, a save carries its own palette:** the labels it uses, in order, with
   its stored ids indexing that list. Loading maps each label to the current table's id, in
   one linear pass. A label the content no longer has is an error that names it.
4. **A renamed label keeps the old name as an alias** in its content entry, so older saves
   still load (as Factorio's migrations do).
5. **Labels will be namespaced when a second content pack arrives** (`core:chalk`), so packs
   never clash.

## Rationale
Shipped games converge on this. Minecraft's fixed numeric block ids made mods fight over
numbers until 1.13 moved to namespaced names, with numbers assigned at run time and a
palette per chunk section. Minetest stores a name-to-id table in each saved map block.
Dwarf Fortress refers to materials by token and copies its raws into each save. Factorio
names everything and maps renames with migration files. Skyrim's fixed FormIDs, patched with
a load-order byte for mods, are the counter-example players know for breaking. Dense
numbers per run keep a terrain sample's id small and its lookup a `Vec` index, which matters
at 0.25 m voxels (owner, 2026-12-29).

## Alternatives
| Option | Reason rejected |
|---|---|
| Fixed numbers in content (`id: 7`) | Allocated by hand and unique forever; packs clash (Minecraft before 1.13, Skyrim's FormIDs) |
| Ids hashed from labels | 8 bytes a sample, sparse so lookups need a map, and a rename still changes the id |

## Premortem
Six months on, this has failed. Why?
- **A label is renamed and old saves break.** *Warning sign:* a content change that renames a
  label. *Guard:* point 4's alias, checked by a test once saves exist.
- **Something stores a raw id without a palette** (a cache file, a network message, a log
  replayed later). *Warning sign:* a `MaterialId` in a type that is serialised. *Guard:* ids
  don't implement `Serialize`.
- **Remapping a large save is slow.** *Warning sign:* load time that grows with the world's
  size. *Accepted:* one linear pass at load; per region once chunks arrive (#78).
- **Ids are compared across tables** (two worlds, or before and after a reload). *Warning
  sign:* an id from one `Materials` used with another. *Accepted:* the same content gives
  the same ids (spec 0130 R1); different content is a reload, which remaps.
