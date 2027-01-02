# Decision 0184-16: A span of time in seconds, beside whole ticks

- **Status:** accepted
- **Date:** 2027-01-02
- **Supersedes:** none (adds to Decision 0016-1's whole ticks, which still count simulation
  truth)

## Decision
1. **`quantities::time::TimeSpan` is a span of time in seconds, any fraction of a tick**
   (owner, 2027-01-02): finite and never negative, its constructor refusing anything else.
   It says how long a movement takes, such as a step's swing of 0.37 s, where
   `SimDuration`'s whole 30 Hz ticks can't.
2. **Simulation truth still counts whole ticks.** The world's clock, its steps and
   `SimTime` stay in `SimDuration`; a `TimeSpan` is made from one (`TimeSpan::of`) where a
   rule needs fractions, and never turns back into ticks.
3. **The gait is written in unit types** (the review of #231, owner: units are types): its
   times are `TimeSpan`s, its headings `Angle`s, the feet's and the capsule's places
   `WorldPosition`s, its velocity a `Velocity` and a leg's length a `WorldDistance`. A foot
   that can bear the body for ever has no time (`None`), not `f64::MAX`. Plain `f64`s stay
   only inside a function's own arithmetic, and for shares, which have no unit.

## Rationale
The gait's times are continuous: how long a swing lasts depends on the leg's length and the
speed, and a swing ends part way through a tick. Rounding them to ticks would change the gait
(a cadence that jumps in 33 ms steps as the body speeds up), and letting `SimDuration` hold
fractions would loosen the whole ticks the world's stepping relies on. A second type keeps
both exact.

## Alternatives
| Option | Reason rejected |
|---|---|
| Round the gait's times to whole ticks (`SimDuration`) | One time type, but the cadence steps by a tick as speed changes, and a swing's timing stutters between two tick counts |
| Let `SimDuration` hold fractional ticks | One type and exact timing, but the world's clock would then need rounding wherever it counts ticks |

## Premortem
Suppose it was chosen, and six months on it has failed:
- **The two time types got mixed up**, a span converted back into ticks or added to a
  `SimTime`. Warning sign: conversions between them scattered through the code rather than
  at one `TimeSpan::of`.
- **Spans leaked into simulation truth**, a rule's timer kept in seconds and drifting from
  the ticks. Warning sign: a `TimeSpan` in `game-sim`'s stored state rather than in a
  body's movement.
