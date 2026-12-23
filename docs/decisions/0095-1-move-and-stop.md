# Decision 0095-1: The player's commands and creatures' intents are `Move` and `Stop`

- **Status:** accepted
- **Date:** 2026-12-23
- **Supersedes:** in part, Decision 0020-2 (the command `Walk(Direction)`, and facing
  "updated by walking") and Decision 0016-2 (the intents `Stand` and `Walk(Direction)`)

## Decision
- **The player's commands** (`api::Command`) are `Move(Direction)` and `Stop`.
- **A creature's intents** (`game_sim::intent::Intent`) are `Move(Direction)` and `Stop`.
  `play` turns each command into the matching intent for the character.
- **Means-neutral.** `Move` says which way, not how; the body and its abilities decide
  whether that is walking, and later crawling, climbing or swimming (spec 0004; #57, #75,
  #88). The facing that touch will use (Decision 0020-2) is the way the creature last moved.
- **`Stop`, not `Stand`.** "Stand" is kept for the posture (#74): standing, crouching,
  crawling. A posture will be a separate choice that lasts until changed, beside the
  movement intent, so that a creature can crouch and move at once.

## Rationale
Spec 0004 made the intent means-neutral (owner, 2026-12-21), but Decisions 0016-2 and
0020-2 still said `Walk`. A walk command would name a means the player doesn't choose, and
would be wrong as soon as the body climbs or crawls. `Stand` for "stop moving" would clash
with the posture of standing once postures arrive (#74), which is known to be coming.

## Alternatives
| Option | Reason rejected |
|---|---|
| `Walk(Direction)`, as Decision 0020-2 said | Names a means; wrong once the body climbs or crawls |
| `Go(Direction)` for the command | A third word for the same idea |
| Keep `Stand` for stopping | Clashes with the posture of standing (#74) |
| `Stay`, `Halt`, `Hold` | `Stay` reads poorly as a command; the others are stilted |
| Postures as intents (`Intent::Crouch`) | A creature holds one intent, so it couldn't crouch and move at once |

## Consequences
- `Intent::Stand` becomes `Intent::Stop` in `game-sim`, its tests and the spike.
- Spec 0006's 3a.3 uses `Command::Move` and `Command::Stop`.
