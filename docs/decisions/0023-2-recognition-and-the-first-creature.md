# Decision 0023-2: Recognition by best overlap, and slice 4's first creature

- **Status:** accepted
- **Date:** 2026-12-19
- **Supersedes:** none

## Decision
1. **Recognition by best overlap.** Perception compares the features made out (Decision
   0023-1) with the concepts the observer holds:
   - **exact:** a held kind matches every feature made out, and the thing is that kind;
   - **likeness:** otherwise the held kind sharing the most features is a likeness ("like
     a rat"), its facts only **assumed**, and the features that differ are noted;
   - **category:** failing that, a held classification whose requirements are all met;
   - **unknown:** failing that, "something", with what was made out.

   Naming a kind needs at least one made-out trait: a silhouette alone fits only
   classifications.
2. **Ties give candidate sets.** Where held concepts match equally, the belief is the set
   of them ("stone, or the soft stuff?"), never one chosen by key. This is where Sundered-
   Sight departs from Abhelm, because slice 3 is about that tie (Decision 0018-1).
3. **Classifications form a ladder from their requirements**: something, then creature,
   object or plant, then a body form, then a family, then a kind. A classification that
   requires more sits lower. Only positive cues count, never an absence: "creature" needs a
   sign of life, so a still creature and a statue can be confused.
4. **Motion is the first sign of life.** A thing seen moving reads as a creature;
   breathing is a finer trait made out up close.
5. **The form chain.** Each perceived thing's update (Decision 0020-2) carries its forms,
   most specific first. A frontend draws the first form it has art for, and falls back to
   the category.
6. **The first NPC mind.** Slice 4's creatures wander, each choosing its own intents at its
   own pace (Decision 0021-2). They don't perceive or react to the player yet.
7. **Content.** A dark room with two creatures: a kind the character knows, and one it
   doesn't, chosen so the unknown one can be **mistaken** at range for the known one ("like
   a rat") until a telling trait is made out.

What the player sees: a shape at the edge of the torchlight; it moves, so it's a creature;
closer, a four-legged silhouette; closer still, fur, and "like a rat"; up close, the trait
that breaks the likeness, or the kind named.

## Rationale
Recognition, likeness, the requirement ladder, positive cues and the form chain come from
Abhelm's design (its Decisions 0137-2, 0342-8), reworked in Sundered-Sight's terms: they run
in perception over observation features. Ties stay visible because uncertainty is the
premise. Motion is the cue the simulation already has. A wandering creature is the smallest
mind that gives motion to see; perceiving and reacting to the player belong with combat or
slice 5.

## Alternatives
| Option | Reason rejected |
|---|---|
| Break ties by key, as Abhelm does | Hides the uncertainty slice 3 exists to show |
| An authored taxonomy of parent links | The ladder follows from requirements without one |
| Breathing as the only sign of life | Only made out up close; motion reads from further off |
| A scripted path instead of a mind | Not a mind; Decision 0021-2 wants each entity deciding for itself |
| A creature that perceives and reacts to the player | More than slice 4 needs; it comes with combat or slice 5 |
| One creature only | No way to show a likeness going wrong |

## Consequences
- Perception gains concepts with requirements and facts, and a recognition rule over
  features.
- `api` updates carry form chains; frontends map form keys to art.
- Slice 4's spec chooses the two creatures, their elements and sizes, and the light levels.
