# Decision 0094-2: A colour is held as 8-bit sRGB and seen as banded OKLab

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** none. It gives Decision 0094-1's first visual property and feature their
  shape.

## Decision
1. **The truth is 8-bit sRGB.** An appearance's colour is three `u8` channels in sRGB,
   written `"#rrggbb"` in content, as any colour picker gives it. The type is plain data
   (`game_sim::materials::SrgbColour`), `Eq` and `Ord`.
2. **What sight reports is OKLab, banded** (`form::PerceivedColour`): lightness and its
   two colour axes (green to red, blue to yellow), each rounded to a whole number of steps
   of one named constant, `PerceivedColour::STEP`. Banded values are integers, so
   perceived colours compare exactly, a volume's palette dedupes them (Decision 0110-1),
   and the headless crates' `float_cmp` ban never comes up.
3. **Both conversions live in `form`, on `PerceivedColour`:** from sRGB, which sight calls,
   and to linear RGB, which the client calls to colour a vertex. No other crate converts
   colours.
4. **3b.1 bands finely:** the step is small enough that the room's colours come back within
   one 8-bit step of what was written. Slice 4 coarsens the bands with acuity and light,
   by a new Decision. Darkness lowers lightness and chroma, and at night only lightness is
   left.

## Rationale
sRGB is how colours are authored and compared exactly. OKLab is a space where equal steps
look roughly equally different, so it is the right place to band a colour by an
observer's acuity and the light, and to ask "does this look like stone?" by distance.
Banding the truth's sRGB channel by channel would tint a grey as it dims, because each
channel rounds differently. Building the conversion now means the feature's type never
changes when slice 4 arrives (owner, 2026-12-28). Keeping both conversions in one crate
means the client and the senses can't drift apart.

## Alternatives
| Option | Reason rejected |
|---|---|
| 8-bit sRGB as truth and feature, OKLab in slice 4 | Least code now, but the feature's type changes in slice 4, along with everything that reads it |
| Linear RGB floats | Hard to pick by eye; comparing for the palette needs a banding step anyway |
| OKLab as the truth too | Perceptual space is a fact about eyes, not about stone; nobody authors in it |

## Premortem
Six months on, this has failed. Why?
- **The banding step is guessed before acuity exists to drive it.** *Warning sign:* slice
  4 changes the step sizes. *Accepted:* 3b.1 bands finely, and the step is one named
  constant.
- **The conversion is copied into the client.** *Warning sign:* OKLab maths outside
  `form`. *Guard:* the client calls `PerceivedColour`'s conversion to linear RGB, tested
  against known pairs in `form`.
- **Two lookalikes land in neighbouring bands by rounding.** *Warning sign:* rock and chalk
  drawn in different colours. *Guard:* they share one appearance entry, so one colour,
  converted one way.
- **8 bits are too coarse for light maths** (slice 4's torchlight and shadow). *Warning
  sign:* banded gradients, or light worked out in `u8`. *Then:* light acts on the
  perceived OKLab colour, never on the stored sRGB.
- **The round trip drifts.** *Warning sign:* a colour drawn visibly off from its
  `"#rrggbb"`. *Guard:* a test that every content colour comes back within one 8-bit step.
