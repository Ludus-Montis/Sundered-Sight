# Decision 0021-1: Every sense reports through one observation API

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none (extends Decision 0018-2 and the `observation` crate of 0020-1)

> Superseded in part by Decision 0086-1: the senses are implemented in a `senses` crate, not in `game-sim`.
> Superseded in part by Decision 0086-2: a tracking handle is a presence number, kept per observer and per sense.
> Superseded in part by Decision 0108-2: what a sense notices is an enum by kind (presence, place), and the subject folds into it.
> Superseded in part by Decision 0110-1: `Feature` lives in `form`, and `observation` re-exports it.

## Decision
All perception, by every sense and for every entity (the player's character and NPCs
alike), goes through one path:

```
occurrence in the world → what it emits → each perceiver's senses → an observation each
  → perception (beliefs) → a mind chooses a response
```

1. **Occurrences are emitted once, for any number of observers.** A window smashing is
   one event with what it gives off: sound (loud, sharp, shattering), perhaps light or
   vibration. Ongoing states (someone crouching in shadow, the grey of a wall) are
   sampled by senses as they look, listen or touch. Neither knows who will notice.
2. **One `Sense` interface in the simulation.** Each sense (sight, touch, later hearing,
   smell, …) takes what is emitted or present, the perceiver's effective ability
   (Decision 0018-2) and the conditions between them (distance, light, walls), and
   returns observations for that perceiver. Those who can't perceive it get none.
3. **One `Observation` type**, in the `observation` crate:
   - the observer, the sense, and when;
   - the subject, as a **tracking handle** for that observer, never a true id: "figure #3"
     while it stays in view, a new handle once it is lost;
   - where, as a perceived position with its precision ("roughly north-east, roughly
     30 m");
   - **features**: an open `Feature` vocabulary that grows as slices need it (hardness in
     3b; build, posture, gait in slice 4; loudness and timbre with hearing), each value
     banded to the perceiver's resolution.
4. **Observations carry cues, never interpretations.** "Breaking glass", "sneaking", "Tom"
   and "suspicious" are not in an observation. Perception derives them from features and
   the observer's knowledge: someone who knows the sound hears glass; a child sees a
   crouched figure playing where a guard sees a prowler.
5. **One entry point into perception**: an observation updates that perceiver's knowledge
   and beliefs. What happens next is a mind's choice (Decision 0021-2), or the player's.

Slice 3 uses it for sight of terrain (3a) and touch (3b).

## Rationale
One path keeps every sense and every entity honest in the same way: nothing reaches a mind
except through an observation built at that perceiver's resolution, and no observation
names the truth. Emitting an occurrence once matches the world (one crash, many ears) and
scales: cost follows who is near enough to perceive it. Tracking handles let a guard follow
a figure without the simulation telling them who it is. Keeping interpretation out of
observations is what lets knowledge matter: the same cues, understood differently.

## Alternatives
| Option | Reason rejected |
|---|---|
| A type and pipeline per sense | Each new sense repeats the plumbing and its rules for honesty |
| Observations carry the true entity id | Leaks identity; recognition would be pointless |
| Observations carry interpretations ("sneaking") | The simulation would decide what the observer understands |
| Each observer queries the world for what it wants to know | Asks the truth directly; nothing limits it to what the senses allow |

## Consequences
- `observation` holds `Observation`, `Sense` kinds, `Feature`, tracking handles and perceived
  positions; `game-sim` implements the senses; `perception` consumes observations.
- Tracking handles are kept per observer by the simulation.
- Hearing, smell and other senses add a `Sense` implementation and features, not a path.
