# Decision 0079-1: Scenarios hold keys over ticks, and a capture runs one tick a frame

- **Status:** accepted
- **Date:** 2026-12-21
- **Supersedes:** none

## Decision
1. **Held keys.** A showcase scenario scripts input as segments in order, each holding
   some of the spike's movement keys (`w`, `a`, `s`, `d`, `up`, `down`, `left`, `right`)
   for a number of frames. The spike presses them where a player's keys arrive, so they
   reach the character through the same key-to-intent mapping (spec 0007).
2. **One tick a frame while capturing.** When the spike is given any capture argument,
   its clock advances exactly one fixed step per frame, whatever the frame took to render.
   A frame number is then a tick number, for inputs, stills and the clip alike. A played
   spike keeps its real-time clock.

## Rationale
The spike steps the world on Bevy's fixed timestep, which follows real time. On CI's
software renderer a frame can take several ticks' worth of time, so the fixed step catches
up with several ticks in one frame. A script timed on that clock would put the character
somewhere different on each run, and a still or clip frame would show a different tick.
Locking a tick to a frame makes the capture deterministic, as the simulation already is
(spec 0004, R8). Holding keys, not setting intents, exercises what a player does, and
keeps scripts valid when keys turn into api commands (step 3a).

## Alternatives

| Option | Reason rejected |
|---|---|
| Inject `Intent`s directly | Skips the key mapping a player goes through, and its format changes when intents move behind the api |
| Keys over frame ranges on the real-time clock | Ticks per frame vary on a slow renderer, so where the character ends up isn't deterministic |
| Absolute frame ranges instead of segments in order | Retiming one leg means renumbering every later one |

## Consequences
- `after_frames` in a scenario now counts ticks too; the existing still is unchanged in
  what it shows.
- A capture runs as fast or as slow as rendering allows; its timeout grows with a clip's
  length.
