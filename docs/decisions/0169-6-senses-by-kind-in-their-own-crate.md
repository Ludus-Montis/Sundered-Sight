# Decision 0169-6: A creature's senses are kept by kind, from a crate of their own

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (#169's fix 7)

## Decision
1. **`SenseKind` moves into a crate of its own, `sense-kind`** (owner, 2026-12-31, choice B).
   It depends on nothing, so `game-sim` can name a sense; `form` re-exports it, so every
   crate that named `form::SenseKind` or `observation::SenseKind` is unchanged. A sense isn't
   a quantity, so it doesn't belong in `quantities` (owner). `SenseKind::ALL` is the one list
   of senses, as `Property::ALL` is of properties (Decision 0169-1).
2. **A creature's senses are a map:** `Physique.senses: BTreeMap<SenseKind, SenseAbility>`,
   and `World::ability(id, sense)` is the one place a rule asks how a creature senses. It
   replaces `touch_of` and `sight_of`. A sense not in the map is one the creature lacks.
3. **Content keys senses by name:** a character's `senses: { touch: { acuity: 4 }, … }` in
   `room.json5`, and a kind's `by_sense: { sight: {…}, … }` in `kinds.json5`, each under any
   sense's name. An unknown name is refused as a parse error, as an unknown property is. A
   sense's content name lives in one place (`apps/game/src/sense_names.rs`).
4. **A character may lack a sense:** a room giving it no sight loads, and its sight makes out
   no terrain. Which senses the host runs is still a fixed list (`host::Actor::new`), until
   #179.

## Rationale
The audit (#169) found a field, an accessor and a content field for each sense. Echolocation
joining `SenseKind` (Decision 0169-5) showed that each new sense would add one of each, three
times over. Keyed by sense, a new sense needs only its name and the arms an exhaustive match
asks for.

## Alternatives
| Option | Reason rejected |
|---|---|
| `SenseKind` in `quantities` | A sense isn't a quantity (owner) |
| `game-sim` depends on `form` | World truth would depend on the crate for what is seen of it |
| A sense enum of `game-sim`'s own | Two lists of senses to keep in step |

## Premortem
Six months on, this has failed. Why?
- **A crate that never grows:** `sense-kind` holds one enum for good. *Warning sign:* #179
  still unsettled after slice 4. *Cost:* one more area in CI and the tooling's lists.
- **Senses become content** (#179), and the enum gives way to ids. *Warning sign:* #179's
  spec. *Then:* the id replaces the enum here, behind the same `ability(id, sense)`.
- **A character silently lacks a sense** because content left it out. *Warning sign:* a
  character that sees nothing, with no error. *Then:* the background or species says which
  senses a character must have, and loading checks it.

## Consequences
- `sense-kind`: a new headless crate, in `Cargo.toml`, CI's areas and jobs, the crate
  boundaries, the size check, mutants, pre-commit, the session hooks and CLAUDE.md.
- `game-sim`: `Physique.senses`, `World::ability`; `Physique` is no longer `Copy`.
- `senses`: sight and touch ask `ability`.
- `game`: `sense_names`; `room.json5` and `kinds.json5` key senses by name.
