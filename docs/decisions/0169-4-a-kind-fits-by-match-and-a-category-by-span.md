# Decision 0169-4: A kind fits by what it matches, and a category by what its kinds span

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** in part Decision 0130-5 point 1 (#169's fix 4)

## Decision
1. **A fit has two counts** (owner, 2026-12-31, choice A′): what a kind *matched* of what a
   sense made out, and what it *contradicted*. A property it doesn't describe, colour
   included, is neither: it no longer "matches anything".
2. **Each question takes the count it needs:**
   - *recognition* (a guess, and what a later sense takes a patch to be): the kind matches
     something and contradicts nothing (Decision 0023-2's *exact*, which needs one made-out
     trait);
   - *surprise* and *set apart*: something made out contradicts the kind. What a kind doesn't
     describe never surprises.
3. **A category spans what lies within it** (owner): a kind with kinds under it allows, per
   property and sense, the least range holding every range its kinds allow, however deep.
   Where any of them doesn't describe a property, nor does the category. It is worked out when
   read, never stored, so a kind learned under it widens it at once: after chalk, rock spans
   chalk's softness and stone's hardness.
4. **A category states no range of its own:** content giving one is refused when the kinds
   are known (`KnowledgeError::RangedCategory`). `rock` in the base content loses its
   hardness.
5. **Guessing is unchanged otherwise:** the kinds that match, less any broader than another.
   So a category is guessed when what was made out lies within its span but no kind under
   it matches (Decision 0023-2's *category*); kinds that tie still give the candidates, under
   their shared broader kind.
6. **Not yet:** *likeness*, ranked on the matched count, waits for its slice. A fit keeps no
   count of what it doesn't describe until a rule reads one.

## Rationale
The audit (#169) found that one yes-or-no fit served two questions: whether a thing *is* a
kind, and whether anything rules a kind *out*. Treating "not described" as a fit made a kind
that describes nothing, such as the unnamed kind formed over a surprise, fit everything, and
let content's rock disallow the chalk learned under it. Two counts answer both questions, and
best overlap ranks on the same counts later, so fitting stays in one place
(`perception::knowledge::fit`).

## Alternatives
| Option | Reason rejected |
|---|---|
| A: two counts, categories as stated | Left rock disallowing chalk, and an empty category fitting nothing |
| B: a yes-or-no fit needing one match | Likeness would need counts, and a second fit beside it |
| C: wait for likeness's slice | The empty unnamed kind would keep fitting everything until then |
| A category's stated range widened by its kinds | Two sources for one range; learning could still break it |

## Premortem
Six months on, this has failed. Why?
- **The span is too generous:** stone at hardness 5 to 10 and chalk at 1 make rock 1 to 10, so
  something at 3, unlike anything known, is "rock". *Warning sign:* things plainly foreign
  called by a category. *Then:* span the union of its kinds' ranges, not the least range
  holding them.
- **One wrongly learned kind stretches its category.** *Warning sign:* a category's guesses
  turning vaguer after a single surprise. *Then:* kinds revisable by later evidence.
- **One matched feature is too little:** a dim glance making out one property names a kind.
  *Warning sign:* confident guesses from poor conditions. *Then:* likeness ranks on the
  matched count, and conditions (Decision 0169-2) limit what is made out.
- **Spans cost more as kinds grow:** a category's kinds are sought on every fit, O(n²) in n
  kinds. *Warning sign:* a hitch on reread with many kinds. *Then:* keep each category's kinds
  as learning adds them.

## Consequences
- `perception`: `Fit`, `Knowledge::fit` and a category's span in `knowledge/fit.rs`; `Kind`
  keeps only its stated ranges; `KnowledgeError::RangedCategory`; `Range::hull`.
- `content`: `rock` states no hardness.
