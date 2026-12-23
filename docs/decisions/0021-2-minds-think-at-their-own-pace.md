# Decision 0021-2: Each entity's mind acts on its own beliefs, at its own pace

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none

> Superseded in part by Decision 0086-1: minds run outside `game-sim` (from `play`, or a `minds` crate), not inside it.

## Decision
1. **Every entity has its own mind.** It chooses its own intents from its own beliefs,
   needs and role. The simulation never decides for it: it is the referee and the clock.
   Each tick, senses produce observations (Decision 0021-1), minds update beliefs and, when
   due, choose intents, and the world applies every intent under its rules in a fixed
   order. The player's character is an entity whose mind is the player.
2. **Minds act only on beliefs.** An NPC mind never reads the truth (pillar 6). `game-sim`
   may use `perception` for NPC minds; perception still can't see the truth (Decision
   0020-1).
3. **Minds think at their own pace.** A mind thinks at its own cadence, or when an
   observation wakes it, not every tick.
4. **Reaction time.** Between an observation and the earliest response to it lies the
   observer's **reaction time**, an effective ability (Decision 0018-2) that can differ by
   creature, skill and condition (alert, drowsy, drunk).
5. **Cues must last to mean something.** Perception builds interpretations from cues
   sustained over time: one tick of a crouched figure is not "sneaking". How long a cue
   must hold, and how much evidence it takes, can depend on the observer's knowledge and
   attention.

Together, 4 and 5 mean a guard who glimpses a crouch for a moment does nothing, while one
who watches it persist, and has time to react, may follow or challenge. A townsperson's
mind, with other roles and knowledge, might call out, raise the alarm or fetch a guard.

## Rationale
Independent lives (pillar 6) need minds that decide for themselves on what they believe.
Thinking at a cadence, not every tick, is what lets many entities run at once; reaction
time makes that cadence a property of the creature, not an engine limit. Requiring cues to
persist stops a single tick of noise from triggering responses, and gives stealth room:
brief exposures can go unnoticed. Applying intents in a fixed order keeps the world
deterministic even if minds later decide in parallel from a read-only snapshot.

## Alternatives
| Option | Reason rejected |
|---|---|
| The simulation scripts each entity's behaviour | No independent lives; nothing to perceive or mistake |
| Every mind thinks every tick | Cost grows with every entity; reactions become instant and unrealistic |
| A fixed global reaction delay | Every creature reacts alike; no room for alertness, skill or condition |
| React to any single observation | One tick of a crouch would trigger a response; stealth is impossible |
| A thread per entity | Not deterministic |

## Consequences
- Arrives with the first NPC mind (slice 4 or later); slice 3's only mind is the player.
- Distant entities can later live coarser lives (schedules) until they matter.
- Reaction time joins touch as an effective ability; perception gains interpretation over
  time windows.
