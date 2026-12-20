# Decision 0019: The showcase captures the real spike in CI, on a software renderer

- **Status:** accepted
- **Date:** 2026-12-18
- **Supersedes:** none

> Superseded in part by Decision 0042: point 4, the site also shows main's latest capture.

## Decision
1. **What is captured.** The showcase (spec 0005) runs the playable Bevy spike itself and
   saves screenshots with Bevy's screenshot API at a scenario's named moments, so a still
   shows what the player sees. The spike takes them when given `--still <frames>:<path>`,
   then quits; without it, it runs as before.
2. **Where it runs.** In the release workflow (Decision 0004), as a `showcase` job after
   `build`: it reuses the Linux zip that job already makes for every PR that changes the
   game, and for every release. The game is never built only for the showcase. It runs on
   `ubuntu-latest` under Xvfb, with Mesa's lavapipe as a Vulkan driver on the CPU.
3. **Scenarios** are `scenarios/<name>.json`: a title and its stills, each taken after a
   number of frames. Any other key is refused, so timed inputs and clips are new keys
   added when slice 2's walking needs them.
4. **Where captures go.** A PR's stills go to the `showcase-prs` pre-release (its latest
   capture only) and into one PR comment, edited in place. A release's stills are attached
   to its GitHub Release. A Pages site built from the Releases at build time, never
   committed, lists versions newest first (spec 0005's next PR).
5. **Advisory.** Every capture step continues on error. A failure says so in the comment
   and never fails a PR's checks or holds back a release.
6. **Stills** are PNG at the spike's window size, 1280×720. A PR keeps only its latest
   capture; a release keeps its stills as long as the release (the owner, 2026-12-19).
7. A PR that changes only a scenario or the showcase tooling also gets a capture; its
   binary is re-packaged from the cache, not rebuilt.

## Rationale
The owner wants the showcase to show expected behaviour from the specs as PRs land: the
terrain now, the character next, then it walking. Abhelm draws text, so it captures without
a GPU; Sundered-Sight's frontend is Bevy, so the capture needs a renderer. A software
renderer on a stock runner is free and needs no new infrastructure, and the release
workflow already builds exactly the binary to show.

## Alternatives

| Option | Reason rejected |
|---|---|
| A separate capture workflow (`workflow_run`) | Downloading another run's artifact and finding its PR adds moving parts for nothing |
| Build the spike again in the capture job | Minutes of Bevy compile for a binary that already exists (Decision 0004) |
| Render off-screen to an image, no window | Not what the player sees, and needs its own camera setup in the spike |
| Abhelm's binary store | The release workflow's cache already reuses binaries by build inputs |
| A GPU runner | Costs money; flat 2D tiles render fine on the CPU |
| Captures as workflow artifacts only | Artifacts are zips that expire and can't be shown in a comment |

## Consequences
- The spike has a `capture` module and a `--still` flag; `main.rs` only registers it.
- `scenarios/` and `ci/showcase/` are inputs that trigger the release workflow's PR build.
- The `showcase-prs` pre-release (tag `showcase-prs`) holds PR stills; its tag doesn't match
  the version tags (`v*`), so versioning and the changelog ignore it.
- Software rendering is slower: the first frames include compiling shaders, so a scenario
  has minutes, not seconds, before it times out.
- The Pages site needs Pages enabled with source "GitHub Actions", by the owner.
