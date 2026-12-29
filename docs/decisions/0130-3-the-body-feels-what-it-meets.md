# Decision 0130-3: The body feels what it meets; what stands out is cued, and the probe reads it back

- **Status:** accepted
- **Date:** 2026-12-29
- **Supersedes:** in part, Decision 0018-1 (touching as a deliberate action within arm's
  reach, so that walking alone reveals nothing), Decision 0020-2 (a `Touch` command acting
  on the surface the character faces) and Decision 0130-1 point 6 (the pointer ships in
  3b.3)

## Decision
1. **Touch comes from collision** (owner, 2026-12-29). A creature's body touches what it
   meets: the ground underfoot on every tick, and the solid that refuses a move. There is no
   touch command in 3b.2. Touching on purpose, as an intent that moves an appendage the way
   `Move` picks walking or climbing, waits for anatomy or inventory (#140).
2. **The body has a radius.** Movement refuses a step where the upright cylinder between
   step height and head would overlap solid, so the body stops at a wall's surface instead
   of sinking into it, and the first solid point it would overlap is the contact. `game-sim`
   reports each creature's contacts as state; it decides nothing about what they feel like.
3. **Acuity is a band width on the hardness scale,** fixed per creature in content and
   answered by one place in `game-sim` (Decision 0018-2). Bands are anchored at 0. Within a
   quarter of a width of the edge between two bands, touch can't tell which side and reports
   both as one wider band, so 2.9 and 3.1 never feel markedly different. Acuity per body
   part, dulled by what covers it (a steel boot), waits for anatomy (#141).
4. **Touch reports every property of what it meets that touch can reach,** each a typed
   feature at the toucher's acuity. In 3b.2 that is hardness alone; texture is settled at the
   start of 3b.3, temperature and weight later (#142).
5. **Every contact, every tick.** Touch doesn't filter: it reports each contact the body has.
   Perception decides what is new: a contact within a patch's size of a patch it already
   holds, and felt the same, changes nothing.
6. **What is felt is held as felt patches,** beliefs of where and how it felt. A patch
   **stands out** when it feels different from the nearest patch already held, or is the
   first felt; the client shows a short, fading cue where it was felt. A cue can be missed,
   as a creak underfoot can (owner): sounds join as other cues with hearing.
7. **The probe comes forward to 3b.2.** It reads held beliefs back, as Decision 0130-1
   describes, and the client answers it from the beliefs it already holds: no query.

## Rationale
"Touch should be available on collisions" (owner): a body that presses against a wall feels
it, and one that stands on the floor feels the floor. Contact as state keeps the world's
part to physics and leaves feeling to the senses. Reporting everything and judging novelty
in perception puts "what is new to me" in the mind, where 3b.3's expectations will sharpen
it into "what surprised me". A cue that passes and a probe that stays give two ways to
notice: one easily missed, one always there.

## Alternatives
| Option | Reason rejected |
|---|---|
| A touch command run once by `host` | Not how the owner pictures touch: a body that meets things, and later an appendage moved on purpose |
| Touch as an intent now | Needs a stand-in appendage that anatomy would replace |
| Touch running always, reporting only new contacts | Puts "new to whom" in the sense; novelty is the mind's |
| The line body kept, contact at the refused target | The drawn capsule sinks into the wall it touches |
| Named ladders of levels | Each acuity a hand-made table; growth needs in-between acuities |
| A band centred on the truth | Its centre is the true hardness: evidence would leak truth |
| Seeded noise near edges | Repeated touches average to the truth; tests pin seeds |
| A message per contact, or a mark per patch | The floor floods either one |
| A session query for the probe | Makes `api` request and response as well as a stream |

## Premortem
Six months on, this has failed. Why?
- **Players learn by accident and never touch on purpose.** *Warning sign:* the chalk found
  by bumping, not by choice. *Then:* bring #140's reach forward.
- **Gaps narrower than the body now block.** *Warning sign:* the character stuck at a
  doorway or corner it walked through before. *Then:* tune the radius in content; the ring
  of samples stays finer than the terrain's grid.
- **Perception's check for "new" grows costly** as patches pile up. *Warning sign:*
  perception's time per tick rising as you walk. *Then:* index patches by place.
- **The floor floods the beliefs.** *Warning sign:* hundreds of patches after one lap.
  *Then:* larger patches underfoot, or patches merged by region.
- **A material on a band's edge always feels blurred.** *Warning sign:* content values tuned
  to dodge edges. *Then:* move the bands' anchor, a new Decision.
- **Missed cues leave players unaware they felt anything.** *Warning sign:* playtesters
  never using the probe. *Then:* a quiet log line beside the cue.
- **The client's belief lookup outgrows itself** when 3b.3's beliefs carry candidates.
  *Warning sign:* wording about doubt written in the client. *Then:* perception sends ready
  readings.

## Consequences
- `game-sim`: a body radius and a touch acuity in `Physique`, each creature's contacts as
  state, and movement that refuses overlap. Slice 2's walking tests stop a radius short of
  walls.
- `senses` gains `Touch`; `observation` gains `SenseKind::Touch` and a contact; `form` a
  felt hardness band; `view` and `perception` felt patches; the client the probe and the cue.
- 3b.3 builds knowledge, candidates and doubt on these patches, and draws the pattern.
