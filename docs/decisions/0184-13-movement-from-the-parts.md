# Decision 0184-13: Every movement value comes from the parts

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** in part, spec 0184's 4.1 points 7, 8, 10, 11 and 14, where content or a
  share of the height gave these values until 4.2

## Decision
1. **Content stops authoring how a body moves** (owner, 2027-01-01, choice A). Its height,
   mass and sliders (Decision 0184-10) give everything:
   - the capsule: the standing height, and its radius (spec 0184, 4.2 point 5);
   - the step height: the knee's height above the ground, in place of `KNEE_SHARE`;
   - the legs: the hip joint's height, in place of `LEG_SHARE`;
   - the tuck: how far the jump's tuck pose lifts the feet, within the flesh's limits
     (Decision 0184-12), in place of `TUCK_SHARE`;
   - the mantle's reach: the upper chest's height, in place of `MANTLE_REACH_SHARE`, still
     throwaway until 4.4 (#201);
   - mass and its spread: the parts' masses and where they sit;
   - the legs' strength: their muscle, times its quality (point 2), times a constant;
   - walking and running speeds: from the legs' length, as animals' natural speeds are (the
     Froude number): the square root of a share of gravity times leg length, a quarter for
     walking and the whole for running;
   - the turn rate: the legs' strength against the body's resistance to turning about the
     upright, times a constant.
2. **Muscle quality is a slider of its own** (owner: "we may want to have just 'stronger'
   muscles, there will be fantasy elements here and some looks could be deceiving"). It
   scales what a body's muscle gives in strength, and adds no size or mass, so a slight body
   can be strong. 1 is human; its range is wide.
3. **The constants live in `game_sim::world::tuning`,** set so the repository's character
   derives today's values: 1.5 m/s walking, 3.0 m/s running, about 500 N and about a turn a
   second. 4.1's clearance margin (point 10) still applies to the baseline character.

## Rationale
One source for how a body moves: bodies that differ move differently with no rule of their
own (Decision 0184-7 point 4), as 4.1 point 8 and Decision 0184-1 already required of the
anatomy. Muscle quality keeps strength from being read off the body's look alone, which a
world with fantasy in it needs.

## Alternatives
| Option | Reason rejected |
|---|---|
| B: derive the geometry, author speeds, strength and turn rate | Two sources for how a body moves; a muscular body no stronger unless edited by hand |
| Strength from muscle size alone | Looks would always tell strength; against the owner's fantasy bodies |

## Premortem
Six months on, this has failed. Why?
- **Today's feel is lost.** *Warning sign:* play feels unlike 4.1. *Guard:* a test that the
  character derives today's values within a few per cent (point 3).
- **Bodies at the ends of the ranges are unplayable.** *Warning sign:* a preset too slow or
  too weak to play. *Guard:* a test across the sliders' ranges that speeds and strength stay
  within bounds.
- **The strength rule is thin,** and odd bodies get odd strengths. *Warning sign:* a body that
  can't clear its own step. *Guard:* point 10's clearance test on every preset.
- **Muscle quality becomes a cheat dial.** *Warning sign:* every body turned up. *Guard:* its
  range in content, and 1 for every human preset.
- **Heavy bodies won't come round.** *Warning sign:* a heavy preset that turns like a ship.
  *Guard:* the constant, tuned in play; F7 still compares.

## Consequences
- `room.json5`'s character loses `radius`, `strength`, `turn_rate`, `walking_speed` and
  `running_speed`, keeps `height` and `mass`, and gains its sliders.
- `KNEE_SHARE`, `LEG_SHARE`, `TUCK_SHARE` and `MANTLE_REACH_SHARE` go, with their THROWAWAY
  markers.
- 4.3's hurt leg lowers its muscle's strength (4.1 point 8) through the same rule.
