# Decision 0094-1: What things are is content; what a sense reports of them is a feature

- **Status:** accepted
- **Date:** 2026-12-28
- **Supersedes:** none. It settles #94, and extends Decisions 0018-2 (true properties,
  evidence by ability), 0021-1 (an open `Feature` vocabulary) and 0021-3 (materials and a
  shared appearance as data).

> Superseded in part by Decision 0130-2: point 3, sight reports hardness as it looks, from the appearance, and texture is one feature kind for every sense.
>
> Superseded in part by Decision 0130-4: point 5, sight reports apparent hardness and texture as well as colour.
>
> Superseded in part by Decision 0130-6: point 2, a property kind arrives with a settled step, before a rule reads it.

## Decision
1. **Two layers, two words.**
   - A **property** is truth: a value held by the simulation and read by its rules, such
     as a material's hardness or an appearance's colour.
   - A **feature** is evidence: what one sense made out of a property, at that sense's
     resolution (Decision 0021-1). Features live in `form::Feature`, which `observation`
     re-exports (Decision 0110-1).
2. **Content is data; property kinds are code.** Materials, appearances, and later grounds,
   trace kinds and creature kinds, are entries in tables loaded from content (Decision
   0109-1). Each entry gives values to a few property kinds. A rule must know which kind it
   reads, so a new property kind arrives in code together with the rule that reads it.
   Adding a material, or an appearance, is a content change with no code.
3. **Each sense perceives only its own property kinds** (owner, 2026-12-28). Sight reports
   how something looks: its colour, and later texture *as it appears*. It never reports
   hardness, felt texture, scent, or whether a thing is solid or there at all. The eyes may
   be deceived. Touch reports hardness and, later, felt texture. A sense's feature names the
   property kind it made out, never the content entry (no "this is rock", no appearance id).
   A later feature that names a content-defined element (slice 4's fur or toe pads) refers
   to it through an element id in content.
4. **An appearance is a shared content entry of visual properties.** Materials that look
   alike name the same appearance, so "looks the same" is one entry, never two equal sets
   of numbers (Decision 0021-3). A material holds its appearance and its non-visual
   properties, and no visual property of its own.
5. **Sight's features in 3b.1: colour only** (Decision 0094-2). Texture as seen waits until
   something draws it or reasons about it.
6. **Fidelity serves gameplay, not realism** (owner, 2026-12-28). A property kind and the
   rule that reads it are tunable, and fine enough to make an interaction interesting. None
   is a physical model for its own sake. Hardness is an authored, ordered scale (Decision
   0094-3), not a measured one. A physics engine, if one comes (#28, #51), adds its own
   property kinds (density, friction, restitution) beside these, and decides no rule.
7. **Not "trait":** Abhelm's word for these reads badly beside Rust's `trait` keyword.

## Rationale
Truth and evidence are the premise of the game, and the two words keep them apart in code
and in conversation. Content as data makes the common change, a new material or a new
appearance, a data edit. A new kind of property can't be data alone, because some rule
must read it. Tying features to the senses that can perceive them is what lets sight be
fooled while touch isn't, and that is slice 3's whole story: rock and chalk look alike and
feel different. One shared appearance entry makes the lookalike exact by construction.
Keeping fidelity at the level of play keeps both authoring and the per-tick cost of rules
in proportion to what the player can tell.

## Alternatives
| Option | Reason rejected |
|---|---|
| Sight reports an appearance id (`Feature::Appearance(id)`) | An id is an interpretation ("stone-look"), not a cue: slice 4's acuity and darkness would have nothing to band, and the client would need the content's appearance table |
| Visual properties on each material, lookalikes by equal values | "Looks the same" becomes a coincidence of numbers: tweaking rock's colour silently splits it from chalk |
| Property kinds as data too | A rule must know what it reads; a property no rule reads does nothing |
| Physically measured properties throughout | Authoring and computing cost grow with realism the player can't see (point 6) |

## Premortem
Six months on, this has failed. Why?
- **Visual properties creep onto materials.** *Warning sign:* a colour or sheen field on a
  material entry. *Guard:* the content loader accepts only an appearance name and
  non-visual properties on a material.
- **`Feature` grows a variant per visual kind, and every consumer matches them all.**
  *Warning sign:* more than about six visual variants, each matched in perception and the
  client. *Then:* group them (`Feature::Seen(SeenFeature)`) by a new Decision.
- **Lookalikes split when banding changes** (slice 4's acuity and darkness). *Warning
  sign:* two lookalike patches drawn differently. *Guard:* a test that rock and chalk give
  the same features, and they share one appearance entry.
- **A sense reports a kind it shouldn't** (sight reporting hardness "because it's there").
  *Warning sign:* a sense reading a property kind outside its list. *Guard:* each sense's
  reading is one function, reviewed against point 3.
- **Fidelity creeps up anyway.** *Warning sign:* a rule whose cost or authoring effort grows
  with how lifelike it is, where the player can't tell the difference. *Then:* cut it back
  to the bands play needs.
