# Decision 0169-5: Patches are held by the sense that made them out

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (#169's fix 5, for patches)

## Decision
1. **Each patch keeps the sense that made it out** (owner, 2026-12-31). A contact is judged
   only against its own sense's patches: one held already, the nearest the same part met,
   and, while that part has met nothing, the nearest of any part. A sense's very first patch
   stands out. Within a sense, nothing changes (spec 0130, 3b.2 and 3b.3a).
2. **Echolocation joins `SenseKind`** (owner), so perception's tests have a second sense that
   makes out a surface at a point. No sense reports it yet. It ranks conditions by fineness,
   as the others do, and the client words it "echoes" and "echoed". Hearing, smell and taste
   wait, since what they make out needs drawing beyond terrain (#179).
3. **The rest of fix 5 is captured:** places and looks per sense, and drawing by the senses
   working now (#177); forgetting (#178); adding a sense, and senses as content (#179).

## Rationale
Smell and taste are among the first character's senses, and both would make patches. Judged
against touch's, a first taste beside a touched patch would almost always stand out, for
being another sense rather than for being unlike what is near. Keeping the sense on the patch
costs one field and one comparison.

## Alternatives
| Option | Reason rejected |
|---|---|
| Wait for the first second sense | The owner chose to fix it now |
| Sight as a stand-in in the tests | A contact by sight reads oddly; echolocation can make out a surface at a point |
| Add hearing, smell and taste now | Each needs drawing and properties of its own (#179) |

## Premortem
Six months on, this has failed. Why?
- **Senses should compare after all:** a taste that matches how a surface felt ought to
  confirm it, not stand apart. *Warning sign:* a spec wanting one sense to confirm another's
  patch. *Then:* compare across senses by kind (the reading), not by features, as looks do.
- **Echolocation is designed differently:** its spec makes it report regions, not contacts.
  *Warning sign:* #179's design has no point contacts for it. *Then:* the tests move to the
  sense that does.

## Consequences
- `form`: `SenseKind::Echolocation`.
- `perception`: `patches::Contact { sense, part, at }`; `Patches::judge` and `hold` take one.
- `bevy-client`: `SenseWords` for echolocation.
