# Decision 0108-2: Evidence and beliefs come in kinds, presences and places, and only changes are sent

- **Status:** accepted
- **Date:** 2026-12-27
- **Supersedes:** in part, Decision 0021-1 (one `Observation` whose subject is a tracking
  handle, with a position and features: the subject now folds into the kind), Decision
  0095-2 (`Belief` as an id, where and how precisely), and Decision 0095-3 (resending the
  whole view each call stays throwaway until Step E: it now sends only changes)

## Decision
1. **What a sense notices is an enum, by kind:** `Noticed::Presence { number, position,
   features }` (something followed over time) or `Noticed::Place(PlaceForm)` (a part of
   space). `Occurrence` (something that happens once) joins when the first sense reports
   one. `Observation`, the `Sense` trait and `Perception::believe` stay as they are: one
   path (Decision 0021-1).
2. **A place has a form:** `PlaceForm::Region(Arc<SampledVolume>)` now; a touched surface
   (3b.2) would be another form, not a fake volume.
3. **A belief mirrors it:** `Belief { id: BeliefId, content: BeliefContent }`, with
   `BeliefContent::Presence { location }` or `BeliefContent::Place(PlaceForm)`, named like
   `view`'s other types (owner, 2026-12-27). Every belief gets a
   `BeliefId` from perception, whatever it is of; which presence or region each belief is
   of stays private to perception, so binding evidence to beliefs later (one belief for
   several regions, or several for one) changes nothing outside it.
4. **`Update::Add`, `Change` and `Remove` stay,** carrying the new `Belief`.
5. **The session sends only what changed.** `host`'s `Shown` sends `Change` only for a belief
   that differs from what it last sent, comparing volumes by `Arc::ptr_eq`, so an
   unchanged region is sent once. `Interpolator` blends presences and passes places
   through.
6. **What is believed is shared; how it is drawn is the frontend's.** Sound believed toward
   a bearing, a smell within an area (#92), an occurrence heard: each is a kind or a
   location of a belief, drawn as the client chooses.
7. **The line between presence and place:** what moves or comes away as a unit is a
   presence (a creature, a door, debris); what doesn't is a place (a wall, a floor). An
   object's form is a sampled volume of its own (#105); marks finer than the spacing, such
   as engravings and claw marks, are traces on a surface (#62).

## Rationale
The owner objected to a separate region-belief beside the belief: two id schemes, two
update paths, and 3b.3's uncertainty about remembered places added twice. One belief with
kinds keeps one of each, and mirrors the evidence, so presence, place and occurrence (spec
0006, 3a.2, settled point 7) hold at both layers. Each kind carries exactly what it has, so
a place without a volume can't be built. A volume behind an `Arc` passes from evidence to
belief to update without being copied. Sending only changes is needed now: resending every
region every frame would have the client re-mesh 18 regions each frame.

## Alternatives
| Option | Reason rejected |
|---|---|
| A separate `RegionBelief` and `Update::Region` | Doubles beliefs: two ids, two paths, uncertainty added twice |
| The volume as a feature of a place | Features are banded cues, not a 58 KB form; a place without a form would be possible |
| The subject carries the volume | `Subject` would lose `Copy` and `Eq`, and mix which thing with what was seen of it |
| `BeliefLocation::Region` | A belief's location is where, not the shape of a place |
| Occurrence folded into presence | An occurrence isn't followed over time; it would get a number and a lifetime it doesn't have |
| `host` turns region observations straight into updates | The client would draw what wasn't believed; 3b.3's uncertainty would have nowhere to live |

## Premortem
Six months on, this has failed. Why?
- **Every consumer matches every kind,** even those that care about one. *Warning sign:*
  many `_ => {}` arms. *Accepted:* matching by pattern (`CLAUDE.md`); look again at a third
  kind.
- **Change detection is costly or wrong:** volumes compared by value, or a change missed.
  *Guard:* spec 0006's `an_unchanged_region_is_never_sent_again` and
  `nothing_unchanged_is_sent_again`.
- **A shared volume is mutated in place.** *Accepted:* behind an `Arc` it is read-only;
  perception replaces it.
- **`Update` sprawls** as kinds grow (surfaces, occurrences). *Warning sign:* a fourth kind.
- **Region and touched surface aren't forms of one thing.** *Warning sign:* 3b.3 merging
  touch into region beliefs. Then the surface becomes a feature of a region.
- **Nesting is noisy:** `Noticed::Place(PlaceForm::Region(..))`. *Warning sign:* helpers
  that only unwrap.
- **The presence/place line blurs** for rubble that settles. *Guard:* the "moves as a unit"
  rule, with the world merging settled pieces back into terrain.
- **`Shown` holds half of Step E's work.** *Accepted:* its marker says the other half
  (resending only changed regions, per chunk, #78).
- **Presences and places need to link** ("the creature stands on that ledge"). *Accepted:*
  a link can name a region, as places are named by location.

## Consequences
- `observation::Subject` goes; `Noticed` is an enum.
- `view::Belief` loses `Copy`; `BeliefContent` joins it.
- 3a.2's and 3a.3's acceptance tests read the new shapes.
- `host`'s `Shown` and `Interpolator` change, and `Shown`'s throwaway marker is reworded.
