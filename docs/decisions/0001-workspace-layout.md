# Decision 0001: One root workspace for the simulation and Bevy; Fyrox stays separate

- **Status:** accepted
- **Date:** 2026-12-16
- **Supersedes:** none

## Decision
The repository root is a Cargo workspace with `crates/game-sim` and `engines/bevy-spike`.
`engines/fyrox-spike` keeps its own workspace (it declares one, with seven member crates)
and is excluded from the root. No engine is a dependency of `game-sim`.

## Rationale
The Fyrox project wizard generates its own workspace; a crate can't belong to two. Keeping
it out also stops ordinary root commands building the Fyrox stack, which the handover
wanted from `default-members`. Bevy's lock file became the root lock file, so no Bevy
dependency version moved.

## Alternatives
| Option | Reason rejected |
|---|---|
| Fold the Fyrox crates into the root workspace | Rewrites the wizard's layout and makes every root build pull Fyrox |
| `default-members` without Fyrox, but members include it | Needs Fyrox's nested workspace removed; same cost as above |
| Separate workspaces for everything | Loses the shared lock, lints and one-command checks |

## Consequences
Fyrox is checked with `--manifest-path engines/fyrox-spike/Cargo.toml`. When an engine is
chosen, or a frontend needs the API crate, revisit whether Fyrox joins the root.
