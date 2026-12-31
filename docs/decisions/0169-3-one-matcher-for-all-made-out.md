# Decision 0169-3: One matcher for whatever a sense makes out

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (#169's fix 3)

## Decision
1. **One matcher** (owner, 2026-12-31, choice A): perception's `match_look` takes any set of
   features a sense made out (`MadeOut`) and matches it once against what the character knows,
   as a `Look` belief.
   - Its sources today are a place's palette entries and a presence's features.
   - Occurrences join it once they exist (owner).
2. **Things that look alike share a look:** a creature made out as grey stone and a grey stone
   wall share one `Look`, so what is learned of one holds for the other.
3. **A presence's belief carries what was made out of it:** `BeliefContent::Presence` gains
   `features`. Its reading is its look's, held once on the `Look` belief, never copied onto the
   presence, so a moving creature clones only its features each tick, and none while nothing
   is made out.
4. **A ping on a creature** reads its look's reading, never a patch near it. While nothing is
   made out of it, it stays "a creature".
5. **Not yet:**
   - features per body part, which come with slice 4's anatomy, when `features` becomes per
     part, each part its own made-out set;
   - patches on presences, from touching one.
   Sight still reports no features of a creature; slice 5's guard needs them.

## Rationale
The audit (#169) found that only terrain was matched against kinds. Recognising creatures by
a second path, as slice 5's guard needs, would duplicate guessing, surprise, learning and
readings. One matcher fed by every kind of thing made out keeps one place for each rule, and
lets the MVP's lesson carry over: what the entry taught of stone holds for a guard that looks
like stone.

## Alternatives
| Option | Reason rejected |
|---|---|
| Presences read by a path of their own | The duplication the audit warned of |
| A copy of the reading on each presence | Cloned every tick as it moves; two places to keep in step |
| Wait for slice 5's spec | The owner chose to settle it now |

## Premortem
Six months on, this has failed. Why?
- **A creature takes on a wall's lesson wrongly:** a grey cloak looks like grey stone, and
  touching a soft wall makes the guard "soft". *Warning sign:* a creature reading as a terrain
  kind it isn't. *Then:* kinds told apart by more than surface features, such as silhouette or
  movement (slice 6).
- **Whole-body features are reshaped in slice 4:** anatomy wants features per part.
  *Warning sign:* 4.2's spec needs per-part looks. *Then:* `features` becomes parts, each its
  own made-out set; the matcher doesn't change.
- **Matching runs on every sighting:** sight reports presences each tick. *Warning sign:* a
  hitch with many creatures. *Bounded:* a look already held is found in O(l) over a handful of
  looks, with no allocation.

## Consequences
- `view`: `BeliefContent::Presence { location, features }`.
- `perception`: `match_look`, fed by places and presences.
- `host`: the interpolator keeps a presence's features; the session compares a presence whole.
- `bevy-client`: `Known` keeps presences' features; a creature's mesh carries its belief
  (`PresenceOf`); `Known::of_look`.
