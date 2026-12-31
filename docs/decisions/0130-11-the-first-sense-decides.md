# Decision 0130-11: The first sense decides; a later one is told only when it differs

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-10 points 3 and 4 (every touch told on its own line;
  `Reading.felt`)

> Superseded in part by Decision 0130-12: a guess no later sense disputes is named alone, with
> no verb.
>
> Superseded in part by Decision 0169-2: point 3, `Reading.found` holds one finding per
> sense.

## Decision
1. **What a belief is first made out by decides what it is taken to be** (owner, 2026-12-31,
   choice C): sight for a look and the patches on it, touch for a patch on a surface not seen.
   Nothing more is needed for it to register as that kind ("looks like stone", "feels like
   stone").
2. **A later sense is told only when it differs** (owner): when what it found is another kind
   than the first sense's guess, or there was no guess. The ping words it on a line of its
   own, in the past ("felt soft and smooth", "looked like stone"). A later sense that agrees
   says nothing in the ping; perception still sends it, for a view of what is known (#154).
3. **Sense-neutral readings:** `Reading` carries `guess: Option<Guess>`, the first sense's
   kind and which sense, and `found: Option<Guess>`, what a later sense found it to be.
   `Guess { kind, by }` returns, without `elsewhere`.
4. **A patch on a surface not seen** is guessed by touch: the one kind, of those known, whose
   ranges for touch fit what was felt, as a look is matched by sight. Sight arriving later
   doesn't yet read such a patch again; no surface in the room is felt before it is seen.

## Rationale
Touching a wall one took for stone isn't news, and the chalk is. Telling only a difference
keeps the ping short and puts the lesson where it is. Keying the rule on the first sense, not on
sight, keeps it right in the dark, where touch comes first and sight may later disagree.

## Alternatives
| Option | Reason rejected |
|---|---|
| Every later sense told (Decision 0130-10 as built) | "felt like stone" on every wall touched: noise |
| Both senses needed before it registers | Every untouched wall reads as a hedge |
| Sight always decides | Wrong in the dark, where touch comes first |

## Premortem
Six months on, this has failed. Why?
- **Whether something was checked can't be told:** *warning sign:* players touch a wall again
  to make sure. *Then:* a faint mark ("looks like stone (felt)"), or the view of #154.
- **"Differs" by kind misses a difference within a kind:** a stone that feels a little off
  reads plain. *Warning sign:* a playtester finds a surface odd that the ping calls ordinary.
  *Then:* compare features, not only kinds.
- **Sight after touch isn't read again:** a patch felt in the dark keeps its touch-only
  reading once seen. *Warning sign:* the dark arrives (slice 4) with patches felt before light.
  *Then:* read a region's patches again when it is first seen.

## Consequences
- `view`: `Guess { kind, by }` returns; `Reading { broader, guess, found, others, features }`.
- `perception`: `Knowledge::candidates` takes the sense; a patch with no look is guessed by
  touch.
- `bevy-client`: the ping's first line by the guess's sense, present tense; a second line only
  for a `found` of another kind, past tense.
