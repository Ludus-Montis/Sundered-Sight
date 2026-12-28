# Decision 0094-3: Hardness is an authored scale from 0 to 10, compared and banded

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** none. It gives Decision 0018-2's "true hardness" its shape.

## Decision
1. **`game_sim::materials::Hardness`** is a value on our own scale from 0 to 10, ordered
   like Mohs's scratch hardness (soil 0.5, chalk 1, rock 6), but not claimed to be Mohs.
   `Hardness::from_scale(f64)` refuses a value that isn't finite or lies outside 0 to 10.
2. **Rules compare it and band it; none treats it as a force.** Touch (3b.2) bands it into
   named levels (soft, firm, hard) at the resolution its acuity gives, so a fine touch tells
   apart two materials a coarse one confuses (Decision 0018-2). Later rules ask "harder
   than": a pick biting chalk and skidding off granite, a blade against stone or bone, what
   can mark what (#62, #89, Step E).
3. **Physics adds its own properties beside it** (Decision 0094-1, point 6): density,
   friction and restitution for a physics engine (#28, #51), and a strength in real units
   only if breaking ever needs forces. Hardness stays what touch and the "harder than" rules
   read.

## Rationale
Every rule that reads hardness asks an ordered question: which band does it feel like, or
which of two is harder. An authored scale answers both and is easy to tune by feel (owner,
2026-12-28: tunable, not lifelike). A continuous value keeps room for a finer touch to find
differences a coarse one misses, which named bands alone wouldn't.

## Alternatives
| Option | Reason rejected |
|---|---|
| Physical indentation hardness (MPa) | Spans orders of magnitude, hard to author by feel, and no rule needs forces before Step E |
| Named bands only (soft, firm, hard) | Already banded, so a finer touch has nothing finer to find: Decision 0018-2's two-acuity test can't pass |
| Real Mohs values | Its steps are uneven (diamond is far more than one step above corundum), and soil has no Mohs number |

## Premortem
Six months on, this has failed. Why?
- **A rule needs forces** (digging time, fracture). *Warning sign:* a rule turning hardness
  into newtons with a fudge factor. *Then:* add a physical property beside it by a new
  Decision; touch keeps reading this one.
- **Soils and sands don't fit a mineral-like scale.** *Warning sign:* arguments over
  soil's number, or many materials crowded below 1. *Accepted:* it's an authored scale;
  values can spread out, as long as their order holds.
- **Arithmetic creeps in** (averages, multiplying by force). *Warning sign:* `scale()` used
  in sums or products. *Guard:* the type offers comparison and its value, nothing more.
