# Decision 0112-1: The repository's folders each have one role: crates, frontends, apps

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** in part, Decision 0020-1 (where `bevy-client` and `game` live, and that the
  released binary is `game`) and Decision 0047 (`bevy-spike` becoming `bevy-client` in place)

## Decision
| Folder | Holds | Rules |
|---|---|---|
| `crates/` | The headless crates only: simulation, senses, perception, view, session | Decision 0080's strict rules; cloud sessions build them |
| `frontends/` | Clients that draw what an `api::Session` sends: `bevy-client` first | The engine spike's looser rules; built in CI and on the owner's machine |
| `apps/` | What composes a game: `game`, the headless library that builds the session, and `sundered-sight`, the binary | Each by what it depends on: `game` is headless (Decision 0112-2); the binary builds Bevy |
| `engines/` | Engine experiments: the Fyrox spike | As now |

The released binary is `sundered-sight`, the name the release zips already carry, run with
`cargo run -p sundered-sight`. `engines/bevy-spike` goes in 3a.5.

## Rationale
`game` isn't a frontend: it builds the world and the session, and will load content as data
(#109). Putting it in `frontends/` would make a second frontend look like its sibling rather
than something it is given. Putting it in `crates/` would end the rule that `crates/` means
headless. A folder per role lets the tooling treat each by where it lives, and keeps a root
`game/` free for the showcase job, which unzips the release there. World-authoring tools
would join `apps/` (#111).

## Alternatives
| Option | Reason rejected |
|---|---|
| Both in `frontends/` (spec 0006's first recommendation) | `game` composes; it doesn't draw |
| `game` in `crates/` | `crates/` would stop meaning headless |
| Keep `engines/` for the client | `engines/` means engine experiments |
| A root `game/` | The showcase job unzips the release into `game/` |

## Premortem
Six months on, this has failed. Why?
- **`apps/` stays a folder of two.** *Accepted:* it still says what its contents are.
  Authoring tools (#111) or a headless scenario runner would join it.
- **Tooling keyed on folders lets a new package slip through,** for example a frontend that
  gets no CI area. *Guard:* `ci/changed_areas.py`'s test fails until every workspace member has
  an area, and the crate-boundary check lists every crate.
- **The binary's rename misses a path,** and a release ships the wrong file. *Guard:* the
  build-key and packaging tests, and the zips every PR builds.

## Consequences
- `CLAUDE.md`'s layout table, CI's areas, the crate boundaries, the release, build key,
  packaging and showcase follow the new paths and the binary's name.
- `engines/bevy-spike` is removed in 3a.5.
