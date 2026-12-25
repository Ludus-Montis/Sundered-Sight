# Decision 0095-4: The crate that runs a player's session is `host`, not `play`

- **Status:** accepted
- **Date:** 2026-12-25
- **Supersedes:** in part, Decisions 0020-1 and 0086-1 (the crate's name, `play`), and the
  name wherever earlier Decisions use it (0009, 0016-1, 0020-2, 0021-2, 0047, 0080)

## Decision
The crate that owns the world, steps it on real time, runs the character's senses, feeds its
perception and tells the frontend what to draw is named **`host`**. Wherever an earlier
Decision says `play`, read `host`. Its session type stays `PlaySession`: a session of play,
which the host runs.

## Rationale
"Play" reads as a player interaction layer, on the frontend's side of the boundary (owner,
2026-12-25). This crate is on the other side: it is the one place where the truth and the
character's view meet, and the frontend never names it. "Host" says that, as a game host or
server holds the world that clients connect to.

## Alternatives
| Option | Reason rejected |
|---|---|
| Keep `play` | Suggests the frontend's side of the boundary |
| `referee` | The simulation is the referee (Decision 0021-2); this crate runs it |
| `game-master` | Fits the premise, but long, and confusable with the `game` binary |
| `session` | Clashes with `api::Session`, the trait it implements |
| `engine`, `driver`, `server` | Taken: Bevy is the engine, a driver chooses a creature's intents (#76), and "server" suggests networking |

## Consequences
- `crates/play` becomes `crates/host`, and the tooling, CI, the crate-boundary allow-list,
  `CLAUDE.md`, the roadmap and spec 0006 follow.
