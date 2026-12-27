# Decision 0095-3: The session tells frontends what to draw; frontends hold no game state

- **Status:** accepted
- **Date:** 2026-12-23
- **Supersedes:** in part, Decision 0020-2 (how updates are expressed, and how `advance`
  becomes ticks) and Decision 0016-1 (the frontend interpolating between ticks)

> Superseded in part by Decision NNNN-2: the session sends only beliefs that changed.

## Decision
1. **Updates are instructions.** `Session::updates()` returns `Update::Add(Belief)`,
   `Update::Change(Belief)` or `Update::Remove(BeliefId)`. `host` remembers which beliefs it
   has sent, so it can tell an add from a change; a frontend does exactly what each update
   says.
2. **`host` blends positions between ticks.** It keeps each belief's last two ticked
   positions and reports positions blended by how far real time has run towards the next
   tick, so every frontend draws the same smooth motion as given. The blend is presentation
   only: the world and perception still step in whole ticks, and nothing blended feeds
   back.
3. **Frontends hold no game state.** A frontend keeps only its own record of what it drew
   for each `BeliefId`, so that it can change or remove it; it never keeps positions,
   blends, ticks or game rules.
4. **`advance` accumulates real time.** It adds real time (`std::time::Duration`) to the
   remainder, steps one tick per 1/30 s and keeps what is left. One call adds at most
   `host::MAX_ADVANCE` (0.25 s) and drops the rest: after a freeze the world resumes rather
   than lurching, and a machine too slow to keep up runs in slow motion. Not calling
   `advance` pauses.

## Rationale
The owner wants frontends to present the simulation, nothing more: game state in a frontend
would be repeated in every frontend, and could drift between them. Blending in `host` gives
smooth motion at any frame rate (owner: "smooth play") without raising the tick rate, and
gives Bevy and a later Fyrox client the same motion. Accumulating with a remainder keeps
world time exact over any frame rate; the cap protects play after a hitch.

## Alternatives
| Option | Reason rejected |
|---|---|
| Upserts (`Holds`, `Dropped`) | Every frontend must track what it has spawned |
| Past-tense kinds (`Added`, `Changed`, `Removed`) | The owner prefers instructions, read as `Update::Add` |
| The frontend blends, from a tick and a progress fraction | Game state in every frontend |
| Each update carries both positions; the frontend blends | Every frontend must blend identically |
| Rounding each `advance` to whole ticks | Drifts; at 60 frames a second a frame rounds to no tick |
| Catching up fully after a freeze | The world lurches, and a slow machine can spiral further behind |
| A higher tick rate for smoothness | Doubles the simulation's cost for a presentation concern |

## Consequences
- `api` has no tick or progress in its types; `host` holds the accumulator, the sent
  beliefs and the last two positions of each.
- Spec 0006's 3a.6 choice "no smoothing" is settled in 3a.3: motion is smoothed from 3a.3.
- Resending the whole view each call stays throwaway until Step E (#78); sending only what
  changed is a change inside `host`.
