# Decision 0086-2: An observer follows a presence by its presence number, one per sense

- **Status:** accepted
- **Date:** 2026-12-23
- **Supersedes:** in part, Decision 0021-1 (the name "tracking handle", and its keeping
  "per observer")

## Decision
1. **The name.** What Decision 0021-1 calls a tracking handle is a **presence number**
   (`observation::PresenceNumber`): an observer's own number for a presence it follows,
   "presence #3", meaningful only to that observer and never the presence's true identity.
   The `senses` crate's `Tracker` keeps them.
2. **Only presences are numbered.** A presence (`Subject::Presence`) is followed over
   time, so it needs continuity. A place is identified by its location or extent, and an
   occurrence happens once; an occurrence may name its source's presence number when the
   sense has been following that source.
3. **Per observer and per sense.** Each sense of each observer numbers what it notices by
   first notice, in its own `Tracker`. Sight's presence #0 and hearing's presence #0 are
   unrelated; an observation's `sense` tells them apart. Deciding that a sound comes from
   a figure that is seen is perception's work, from evidence that holds over time
   (Decision 0021-2).

## Rationale
"Handle" reads as a reference to a resource or something that handles events (a file
handle, a message handler), not as an observer's label for what it follows (the owner).
"Mark" and "track" were rejected because claw marks and footprints are traces (#62), and
"contact" because touch arrives in 3b. A number, scoped to presences, says exactly what it
is and is claimed by nothing physical.

One table per observer shared by all senses would give a sound the number of a figure
seen earlier, telling the character that the noise is that figure when nothing they
perceived says so: the same leak as a true id, one step removed. Per-sense numbers keep the
simulation from making that link, and leave room for deception, such as a thrown voice.

## Alternatives
| Option | Reason rejected |
|---|---|
| Keep "tracking handle" | Reads as a resource or event handler |
| `Mark`, `Track` | Name physical traces: claw marks, footprints (#62) |
| `Contact` | The sonar word, but touch is contact |
| `Tag`, `Label`, `Alias`, `Moniker` | Generic, taken by recognition, or a programming term; `PresenceNumber` pairs with `Subject::Presence` |
| One number table per observer, shared by every sense | Links senses the observer hasn't linked; leaks identity across senses |

## Consequences
- `observation::TrackingHandle` becomes `PresenceNumber`; the `senses` crate's `Tracker`
  gives them out (`Tracker::number_for`), one per sense.
- Spec 0006's 3a.2 and its tests use the new name; perception keys what it follows by
  sense and presence number (3a.3).
- Slice 4's "lost from view, a new number when seen again" is one `Tracker` method for every
  sense (#84).
