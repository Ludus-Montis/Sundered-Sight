# Decision 0130-13: The ping names a look's colour, adjectives in English order

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-8 point 5 (only "white" or "dark" worded, from
  lightness)

## Decision
1. **The ping names the colour sight made out of a look** (owner, 2026-12-31, choice A), from
   its OKLab values:
   - with little colour (chroma below 0.03): "white" at lightness 0.9 or more, "black" at 0.25
     or less, else "grey", "light grey" from 0.75, "dark grey" to 0.45;
   - else a hue: red, orange, yellow, green, cyan, blue, purple or pink by hue angle, "light"
     from lightness 0.8 and "dark" to 0.4; an orange or yellow hue below 0.62 is "brown".

   The room reads "light grey stone", "white stone", "brown earth".
2. **Adjectives come in English order** (owner): opinion, size, physical quality, shape, age,
   colour, origin, material, type, purpose, then the kind. Words of one category are joined
   by commas, categories by spaces: "soft, smooth white rock". Today's words are physical
   qualities (soft, smooth, …) and colour; the order is kept in #153 for properties to come
   (#167).
3. **Under changing light, the best-lit sight is kept** (owner, for slice 4): a colour seen in
   bright light is taken as seen truth, and dim light that makes it look grey doesn't undo it;
   until bright light, the dim colour is assumed. Captured for slice 4, which brings light.

## Rationale
"White" only stood in for colour, to tell the chalk from the grey stone. Naming the colour sight
made out says that directly, and does the same for any look. English adjective order is what a
reader expects, so a list of words reads as a description, not a jumble.

## Alternatives
| Option | Reason rejected |
|---|---|
| Colour only where it tells looks of one kind apart | Needs every look to word one; the owner chose always |
| Lightness only (Decision 0130-8) | Says nothing of hue: brown earth and grey stone alike unworded |

## Premortem
Six months on, this has failed. Why?
- **Colour words change with the light** (slice 4). *Warning sign:* one wall named grey, then
  brown. *Then:* point 3: keep the best-lit colour seen.
- **Every ping is a word longer.** *Warning sign:* the owner finds it noisy. *Then:* word colour
  only to tell looks apart.
- **Hues near a boundary flip names.** *Warning sign:* earth called orange. *Then:* tune the
  thresholds.

## Consequences
- `bevy-client`: a colour is named from OKLab; the ping's phrase orders qualities, colour, kind.
