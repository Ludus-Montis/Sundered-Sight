# Decision 0095-5: An actor is a creature's senses, perception and intent, outside the world

- **Status:** accepted
- **Date:** 2026-12-27
- **Supersedes:** nothing

## Decision
What perceives and acts through a creature, from outside the simulation (Decision 0086-1),
is an **`Actor`**: the creature it acts through (its body, an `EntityId`), its senses, and its
perception. Each tick it senses the world and believes what it observes, and it can set its
body's intent. It is the same for every creature that senses and acts, player's or not.

- **Where an actor's intents come from is its driver** (#76): the player, a mind, an urge,
  a binding. The player's commands are one driver; an NPC's would be another.
- **"Character" stays the word for the actor the player drives** (spec 0004): `PlaySession`
  holds `character: Actor`, and turns the player's `Command`s into `Intent`s for it.
- **No driver abstraction yet.** `Actor` takes an `Intent`, not a `Command`, so nothing in it
  is the player's. A driver trait waits for the first NPC (#76), when what an NPC's choosing
  needs (how often it decides, from what) is known; adding it then changes nothing in
  `Actor`.
- `Actor` lives in `host` for now; it moves to its own crate if actors other than the
  player's come to run outside the player's session.

## Rationale
`PlaySession` was holding the character's senses and perception and setting its intent
directly, which is the character's own business, not the session's (owner, 2026-12-27): the
session runs time and tells the frontend what to draw. What it held is what any creature
that perceives and acts would need, so the type is named for that, and only the source of
intent differs between the player's character and an NPC.

## Alternatives
| Option | Reason rejected |
|---|---|
| `Character` | So far "character" has meant the player's (spec 0004); the shared type would blur it |
| `Agent` | Owner preferred `Actor` |
| `Mind` | An actor also owns its body's intent, and a mind is one kind of driver (#76) |
| `Creature` | Taken: `game-sim`'s body in the world |
| A driver trait now, with a player and an AI version | One user so far; its shape waits for the first NPC (#76) |
| Keep it all in `PlaySession` | Mixes the character's senses and intent with the session's time and frontend |

## Consequences
- `host` gains `Actor`, with `sense`, `beliefs` and `intend`; `PlaySession` holds the player's
  as `character` and no longer holds senses or perception itself.
- Spec 0006's 3a.3 names follow: each tick the character, an actor, senses.
- #76's driver attaches to `Actor` when the first NPC arrives.
