# Decision 0095-2: The character's view is shared data in a `view` crate

- **Status:** accepted
- **Date:** 2026-12-23
- **Supersedes:** in part, Decision 0020-1 (its crate table: `api` depends only on
  `quantities`), as already refined by Decision 0086-1

> Superseded in part by Decision 0108-2: a belief is an id and what it holds (`BeliefContent`), and by Decision 0108-3: `view` also depends on `form`.

## Decision
A small `view` crate holds what the character's view is made of, as plain data: `Belief`
(an id, where it is believed to be, and how precisely) and `BeliefId`. Terrain regions join
it in 3a.4.

| Crate | Depends on (headless crates) |
|---|---|
| `view` | `quantities` |
| `perception` | `quantities`, `observation`, `view` |
| `api` | `quantities`, `view` |

- **Perception produces `Belief`s as its outward view.** Its working state (how it keys
  presences, and later candidate sets and bindings) stays private to `perception`.
- **`api`'s updates carry them,** and `host` passes them through without copying.
- **No link between the sides.** `view` depends only on `quantities`; perception and the
  client share types, never a dependency on each other. The CI crate-boundary check (spec
  0006, 3a.3) holds this.

## Rationale
The client draws beliefs, and perception keeps them: one idea at two layers. Separate copies
in `perception` and `api` would double every shared id as the view grows (regions in 3a.4).
A shared data crate, like `observation` between the senses and perception, keeps one
definition with no dependency between the two sides.

## Alternatives
| Option | Reason rejected |
|---|---|
| Copies in `perception` and `api`, converted by `host` | Two definitions of one idea, doubling with each shared type |
| `BeliefId` in `observation` | The client would reach the evidence crate: sense kinds, presence numbers |
| Types in `api`, with `perception` depending on `api` | Perception would depend on the frontend contract |

## Consequences
- `crates/view` is a headless crate under Decision 0080's rules.
- `perception` and `api` depend on `view`; so may a client.
