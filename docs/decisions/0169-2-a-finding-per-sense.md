# Decision 0169-2: A finding per sense, kept until bettered

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part, Decision 0130-9 point 1 and Decision 0130-10 point 2 (a look is
  felt as its last patch was); Decision 0130-11 point 3 (`Reading.found: Option<Guess>`)

## Decision
1. **A look keeps one finding per later sense** (owner, 2026-12-31, choice B): the kind a patch
   was taken to be, and the conditions that sense made it out under. `Reading.found` is
   `BTreeMap<SenseKind, KnownKind>`.
2. **A finding is replaced only when its sense makes the look out under better conditions**
   (owner): touched with the hand rather than the body, seen in bright light rather than shade.
   A tie keeps the finding already held, so the guess can be derived in any order, colour aside
   (#168).
3. **Each sense ranks its own conditions** (owner): `CompareConditions`, a trait on `SenseKind`
   in `perception`, with one arm a sense, so every sense must have a rule. Today each compares
   how finely it banded what it made out: the narrowest band, as a share of the scale. Bands
   are kept in lowest terms, so a band count can't say this. Light folds into sight's rule with
   #168, and the touching part into touch's with #141.
4. **A new patch is judged against its own sense's finding, else the look's guess:** senses
   don't judge each other's findings.
5. **The ping tells each later sense's finding that differs from the guess,** on a line of its
   own, in sense order.

## Rationale
"The last patch decides" made the guess depend on the order things were touched, and a single
slot would have overwritten one sense's finding with another's. Keeping each sense's best
finding makes the guess depend on how well each sense made the thing out, which is what a
character would trust.

## Alternatives
| Option | Reason rejected |
|---|---|
| A finding per sense, most recent last | Order-dependent: the last touch wins, however rough |
| Defer until a third sense | The owner wants the order-independence now |
| Conditions in `form`'s `SenseKind` | Ranking findings is perception's rule; `SenseKind` stays plain shared data |

## Premortem
Six months on, this has failed. Why?
- **The first rough touch locks a wrong finding in:** equal touches never correct it.
  *Warning sign:* a wall that reads wrong after many touches. *Then:* condition joins the rule
  (#141): the hand beats the body.
- **The narrowest band misleads:** one blurred or one sharp feature decides. *Warning sign:* a
  finding replaced by one no finer overall. *Then:* compare every feature's width, or acuity
  carried in the observation.
- **Per-sense expectation hides a conflict between senses:** sight's stone and touch's soft each
  judge only themselves. *Warning sign:* a surprise that should have been felt and wasn't.
  *Then:* expectations combine across senses.
- **Someone compares conditions across senses.** *Warning sign:* code ranking a touch's
  conditions against a sight's. *Then:* a new rule, never this trait.

## Consequences
- `view`: `Reading.found: BTreeMap<SenseKind, KnownKind>`.
- `perception`: `conditions.rs` (`Conditions`, `CompareConditions`); `Look::found` a finding per
  sense; `Look::taken_as(sense)`; `Look::find`.
- `bevy-client`: one ping line per differing finding.
