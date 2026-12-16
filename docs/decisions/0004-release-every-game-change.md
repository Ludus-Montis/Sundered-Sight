# Decision 0004: Every game change is a semantic-version release with playable builds

- **Status:** accepted
- **Date:** 2026-12-16
- **Supersedes:** none

## Decision
1. **What releases.** Each merge to `main` is one squash commit. When it is a `feat`, `fix`,
   `perf` or a breaking change, the release workflow cuts a version. `docs`, `chore`, `ci`,
   `test`, `style`, `refactor`, `build` and `revert` merges cut none; their commits appear
   in the next release's notes where `cliff.toml` lists them.
2. **Semantic versions.** `fix` and `perf` bump PATCH, `feat` bumps MINOR, and a breaking
   change (`type!:` or a `BREAKING CHANGE:` footer) bumps MAJOR, or MINOR while MAJOR is 0.
   The first release counts from 0.0.0. 1.0.0 is declared by the owner, by hand.
   `ci/release/version.py` holds these rules.
3. **Changelog.** Each GitHub Release shows only its own version's notes, and attaches the
   full `CHANGELOG.md`. Both come from `cliff.toml`. Nothing is committed back to `main`.
4. **Playable builds.** Each release attaches a zip for Windows (built natively on
   `windows-latest` with MSVC, the owner's toolchain) and Linux (`ubuntu-latest`): the
   game and a README naming the version, commit and how to play. A PR that changes the
   game's build inputs or the release tooling builds the same zips as 14-day workflow
   artifacts, for playing before merging; it never tags or publishes.
5. **Binaries are reused by build inputs.** Each binary is cached under a key hashed
   from everything that can change it: the game's folder, the crates it reaches by `path`
   dependencies, the workspace manifest, lockfile and toolchain, the build command and the
   platform (`ci/release/build_key.py`). A run whose key is already cached re-packages
   that binary instead of compiling. Docs, tooling, or a crate the game doesn't use never
   trigger a rebuild.

## Rationale
The owner wants every change versioned, with its own notes, and something to download and
play: the project's "playable slices" goal made visible. Squash merges make one PR one
version. Release assets are where built binaries are kept, so no separate binary store is
needed yet. Committing `CHANGELOG.md` back would mean a bot push or an extra PR per
release; the Release page already shows each version's notes.

## Alternatives
| Option | Reason rejected |
|---|---|
| Release on milestones or by hand (the earlier `changelog.yml`) | Versions only now and then; its `--unreleased` mode would also have overwritten older sections |
| Release every merge | Docs and CI changes would ship identical binaries with empty notes |
| Breaking bumps MAJOR from 0.x | Versions climb fast while prototyping; 0.x is the usual unstable range |
| Committed `CHANGELOG.md` updated by a bot PR | One extra PR per release, and PRs opened by the workflow token start no CI |
| Cross-compile Windows on Linux (Abhelm's choice) | A different toolchain from the owner's; minutes are free on a public repository |
| Building on every PR that touches a build file | Most such changes (lint config, tooling, game-sim alone) leave the binary identical |
| A paths filter to decide PR previews | It can't tell a `Cargo.toml` change the game ignores from one it doesn't |

## Consequences
- Merging the PR that adds this cuts `v0.1.0`: the first commit (`feat: bevy render of
  simple tile map`) was never released.
- PR titles matter more: the type decides whether and how a merge releases.
- Two merges in quick succession can share one release, because a queued run that a later
  one replaces folds into it; the versions stay correct.
- Builds are unsigned: Windows SmartScreen warns on first run, and the README says how to
  continue.
