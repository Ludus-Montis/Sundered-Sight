# Decision 0169-1: One list of properties

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (#169's fix 1)

## Decision
1. **`Property` in `form` is the one list of banded properties** (owner, 2026-12-31, choice
   A), with `Property::ALL` holding each once, in order.
2. **A feature is a colour or a banded property:**
   `Feature::Colour(PerceivedColour) | Feature::Banded(Property, Bands)`. The variants
   `Hardness`, `Roughness`, `Coarseness` and `Slipperiness` go.
3. **Code that treats every property alike uses `Property` directly**, with no list of its own:
   - `fold`'s order;
   - perception's `banded`;
   - what the client ignores of a look when colouring or naming;
   - the kinds content reader's map of ranges.
4. **Code where each property means something different keeps one exhaustive match over
   `Property`**, with no wildcard, so adding a property is a compile error at each place that
   must decide:
   - its truth, in `senses`' `fraction_of`;
   - its content name and scale, in `kinds_file`'s `content_name`;
   - its word, in the client's `property_word`;
   - its shader slot, in the client's `slot`.
5. **`game-sim`'s `Substance` keeps one field per property:** it is truth, and `game-sim`
   doesn't depend on `form`. So do `materials_file`, which builds it, and the shader's four
   values (#169, fix 9).
6. **Kinds content keeps its format:** a range sits under its property's name. Any key a kind
   doesn't otherwise know is read as a property's name, and refused as a parse error unless it
   is one.

## Rationale
Each property was listed by hand in about 11 places: `Feature`'s variants mirrored `Property`,
and code matched them one by one, five times in the kinds reader alone. With one list, a
property is added in about six places, each of which has to say what that property means
there, and the compiler finds them.

## Alternatives
| Option | Reason rejected |
|---|---|
| Properties as data: declared in content, with ids at run time | Loses exhaustive matching; nothing needs properties at run time |
| Keep the variants; convert to `(Property, Bands)` once, in `form` | Cuts about four places, but `Feature` and `Property` still mirror each other |

## Premortem
Six months on, this has failed. Why?
- **A new property is ignored where code matches `Feature::Banded(..)` with a catch-all.**
  *Warning sign:* a property sensed but never worded or drawn. *Then:* the places that must
  decide match over `Property` without a wildcard (point 4); review any new `Banded(..)` arm.
- **`Property::ALL` drifts from the enum.** *Warning sign:* a property never banded. *Guard:*
  `property.tests.rs` places each property by an exhaustive match and checks `ALL` against it.
- **Colour wants ranges too** ("a pale kind"). *Warning sign:* a kind needs a colour range.
  *Then:* colour joins `Property`, with its own band type.
- **A flattened map accepts what a struct refused:** a misspelt `name` or `kind_of` reads as a
  property. *Warning sign:* an odd error for a misspelt field. *Bounded:* it is still refused by
  name, as a parse error.

## Consequences
- `form`: `Feature::Banded`; `Property::ALL`, `Hash`; a guard test.
- `senses`, `perception`, `apps/game`, `bevy-client`: as points 3 to 6.
