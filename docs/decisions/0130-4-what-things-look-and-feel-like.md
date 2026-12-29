# Decision 0130-4: Things look and feel like more than their hardness, and the body slides along what it meets

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** in part, Decision 0094-1 point 5 (sight reports colour only in 3b.1) and
  spec 0004's known limit that a walker meeting a
  wall at an angle stops dead

## Decision
1. **Texture is three axes** (owner, 2026-12-29), each a value from 0 to 1 in content,
   banded by a sense's acuity into `Bands` as hardness is:
   - **roughness:** smooth to rough;
   - **coarseness:** fine to coarse grain;
   - **slipperiness:** grippy to slick.

   Bands are not words: how finely a sense splits an axis is its acuity, and the probe's
   words only phrase a band's middle.
2. **True on materials, apparent on appearances** (Decision 0130-2). A material holds its
   hardness and its three texture values, and touch reads them. An appearance holds its
   colour, an apparent hardness and an apparent value for each texture axis, and sight reads
   them. Chalk shares rock's appearance, so it looks hard, fine and rough, and feels soft.
   Content refuses a material or appearance missing any value.
3. **Sight has an acuity** too: `Physique` gains `sight: SenseAbility`, and content gives the
   character `sight: { acuity }`.
4. **Wetness is an environment state** (owner's spike, #147), not a material property: rain
   and exposure raise it, heat and wind dry it, and a material's porosity sets how much it
   darkens. It waits for weather.
5. **The body slides along what it meets** (owner). A move the body's side refuses is tried
   again along the wall: the heading with its part into the wall taken out, at the speed
   that part leaves. The body stays pressed against the wall, so touch keeps feeling new
   patches. Head-on, nothing is left, and it stops.

## Rationale
"Touch should report on anything we can consider" (owner): a surface feels like more than
its hardness, and three texture axes cover most of what is told apart by hand, by touch
research's usual dimensions. One shape for every axis, a value banded by acuity, reuses
everything built for hardness. Apparent values on appearances keep each sense to what it
can reach, which is what lets the eyes be wrong. Sliding is how a hand learns a wall: a body
that stops dead feels one patch and then nothing.

## Alternatives
| Option | Reason rejected |
|---|---|
| One roughness axis | Too few: chalky and gritty both "rough" |
| Named texture kinds (gritty, smooth, chalky) | Interpretation in evidence; can't be banded or compared across senses |
| Texture only on materials | Sight couldn't say "looks rough"; the probe on an untouched wall says nothing |
| Slide by axis (x, then y) | Works only for walls along the axes |
| Keep stopping dead | Touch is spotty: you can't run your side along a wall |

## Premortem
Six months on, this has failed. Why?
- **Authoring cost:** every material and appearance needs seven values. *Warning sign:*
  content copied unchanged. *Guard:* content refuses a missing value; #139 lists mismatches
  between how things look and feel.
- **The axes overlap,** roughness and coarseness confused in play. *Warning sign:*
  playtesters can't tell them apart. *Then:* merge them; content is data.
- **Sliding jitters in corners.** *Warning sign:* the character trembling where two walls
  meet. *Guard:* if the slide is refused too, the body stays.
- **A slide climbs a step it was pressed against.** *Warning sign:* a slide onto the lower
  step. *Then:* a slide keeps the height it started at.

## Consequences
- `game-sim`: texture values on materials and appearances; `sight` in `Physique`; sliding.
- `form`: `Feature::Roughness`, `Coarseness` and `Slipperiness`, each `Bands`.
- `senses`: touch reports all four properties; sight reports colour, apparent hardness and
  apparent texture, at its acuity.
