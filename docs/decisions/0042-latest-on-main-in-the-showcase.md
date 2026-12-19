# Decision 0042: The showcase site shows main's latest capture above the versions

- **Status:** accepted
- **Date:** 2026-12-20
- **Supersedes:** Decision 0019, point 4, in part (the site lists more than versions)

## Decision
1. **What is shown.** Above its versions, the showcase site shows "Latest on main": the
   stills of `main`'s latest capture, with the commit they show and when they were taken.
2. **When main is captured.** The release workflow builds and captures `main` without
   releasing when a push changes the game's build inputs, a scenario or the release or
   showcase tooling (the same test a PR's preview uses), and when it is run by hand
   (`workflow_dispatch`). A release's push is captured as before.
3. **Where it is kept.** The `showcase-main` pre-release holds one capture: its stills
   (`showcase-<scenario>-<still>.png`) and its `showcase.json`, titled after the commit.
   A new capture replaces it, and only a capture of every scenario does, so a failure keeps
   the last good stills. The site is then dispatched to rebuild.
4. Everything stays advisory, as in Decision 0019.

## Rationale
The site showed nothing: v0.4.0, the terrain release, was built before the capture flag
existed, and the merges since were docs and CI, which release nothing (Decision 0004). The
owner wants the site to show the game as it is now, not only at its last release. A
capture of `main` reuses the same build, scenarios and capture as a release.

## Alternatives

| Option | Reason rejected |
|---|---|
| Backfill v0.4.0 with today's capture | The stills would come from a binary v0.4.0 didn't ship |
| Wait for slice 2's release | The site stays empty until then; the owner chose against it |
| Capture every push to main | Docs and CI merges would rebuild and re-capture an identical game |

## Consequences
- A push to `main` that changes the game builds its zips as workflow artifacts even when it
  releases nothing; its binary is cached by build inputs, so a later release reuses it.
- The release workflow can be run by hand on `main` to refresh the capture now.
- Spec 0005 gains R7 and a line in R5.
