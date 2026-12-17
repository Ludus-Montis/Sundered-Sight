# Decision 0003: Coordinates and distances are separate types

- **Status:** accepted
- **Date:** 2026-12-16
- **Supersedes:** Decision 0002, in part: its "`WorldPosition` is three `WorldDistance`s"

## Decision
A `WorldPosition` is three `WorldCoordinate`s (x, y, and z for physical elevation). A
`WorldCoordinate` is signed f64 metres, finite and within ±`LIMIT_METRES`. A
`WorldDistance` is a length: f64 metres, finite and never negative. Both normalise `-0.0`
to `0.0`. The rest of Decision 0002 stands: f64 metres in private fields.

## Rationale
One type was doing two jobs. A coordinate needs a limit so that sums can't overflow to
infinity. But the distance between two in-range coordinates can reach about 3.5 times
that limit (2√3 × limit corner to corner). Under one type, `distance_to` would either fail
with an error that means nothing, or quietly bypass its own constructor. With
separate types, bounded coordinates guarantee every distance fits, so `distance_to` is
infallible. "A distance is never negative" becomes a type fact. This is the usual
point/vector split from affine geometry; a signed displacement joins it when movement
needs one.

Normalising `-0.0` keeps a later `Eq`/`Ord`/`Hash` (through `total_cmp` and `to_bits`)
consistent with `==`, at the cost of one comparison per construction.

## Alternatives
| Option | Reason rejected |
|---|---|
| One type; `distance_to` returns a `Result` | Every caller handles an error that cannot happen |
| One type with a wider range; `WorldPosition::new` checks a tighter limit | The invariant lives in two places, and negative "distances" stay representable |

## Consequences
- The world limit is a precision choice: f64 spacing at the edge is about limit × 2⁻⁵²
  (1e9 m gives about 0.12 µm). Spec 0001 suggests 1e9 m.
- A signed displacement type (position + displacement → position) comes with movement.
