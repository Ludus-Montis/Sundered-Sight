# Decision 0047: Bevy is the first frontend

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none

> Superseded in part by Decision NNNN-1: `bevy-spike` becomes `frontends/bevy-client`, beside `apps/game` and `apps/sundered-sight`.

## Decision
Bevy is the game's first frontend. In slice 3a, `bevy-spike` becomes `bevy-client`, the
presentation library behind `api::Session` (Decision 0020-1), and the released game is
built with it. The Fyrox spike stays in the repository as a reference, as the handover
asked: unchanged, out of the root workspace and not built by CI. Decision 0001's "when an
engine is chosen" is answered here: Fyrox doesn't join the root workspace.

Another engine, if one comes, is a second client implementing the same `Session`. The
simulation and `play` don't change for it.

## Rationale
Every slice so far, the showcase capture (Decision 0019) and the released zips are built
on Bevy, so naming it records what is already true and lets 3a name its crate. The
choice is cheap to revisit: after 3a a frontend touches the game only through
`api::Session`, so the worst case is redoing the integration between the game and a new
client, not the game itself.

## Alternatives
| Option | Reason rejected |
|---|---|
| Keep the choice open until a slice forces it | Nothing is gained by waiting: the split already keeps switching cheap, and 3a needs a client name |
| Fyrox first | Its editor would help build rooms, but nothing is built on it yet and no slice needs an editor |
| Remove the Fyrox spike now | The handover asked to keep both spikes; it costs nothing while it stays unbuilt |

## Consequences
- Slice 3a creates `bevy-client` and `game` (Decision 0020-1) without revisiting the engine.
- A Fyrox CI job stays deferred (roadmap). Removing the Fyrox spike would be a new Decision.
- If a later slice needs what Bevy does badly (an editor, or 3D tooling), that is a new
  Decision, and a second client.
