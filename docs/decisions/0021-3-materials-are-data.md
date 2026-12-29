# Decision 0021-3: Materials are data, and their labels are not what characters call them

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none

> Superseded in part by Decision 0109-1: the table is loaded from JSON5 content files, not built in code.

## Decision
A material is a `MaterialId` into a table of definitions held by the simulation: a
developer label, its true properties (hardness first) and its appearance. Terrain stores
ids. The table is built in code for now and moves to content files when the `content`
crate arrives.

Materials that look alike share an appearance entry, so "looks the same" is literal: rock
and the soft material of slice 3 have one appearance and different hardness.

A material's label is for developers and content only; the player never sees it. What a
character calls a material is knowledge (Decision 0018-1): unnamed at first, then whatever
they learn, which may be a local name or wrong. "Chalk" is the soft material's label for
now.

## Rationale
The soft material must be distinct in truth because its properties differ, but its name
is not something the character can know. A table makes a new material a new row rather
than a change to every match on an enum (Decision 0007's open/closed), and leads straight
to content files. A shared appearance entry makes the lookalike case exact and testable.

## Alternatives
| Option | Reason rejected |
|---|---|
| An enum variant per material, properties by `match` | Each material edits code in several places |
| Content files now | No `content` crate yet; a table built in code is enough for a few materials |
| Use the material's label as what characters see | Shows the truth; names are knowledge |

## Consequences
- 3b changes `terrain::Material` (the owner's code) from an enum to an id into the table.
- Appearances become data the sight sense reads; hardness, data the touch sense reads.
