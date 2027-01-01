# Decision 0184-15: Anatomy in a headless crate of its own

- **Status:** accepted
- **Date:** 2027-01-01
- **Supersedes:** none (adds a headless crate, as Decisions 0020-1, 0086-1, 0095-2, 0108-3,
  0112-2 and 0169-6 did)

## Decision
1. **`crates/anatomy` holds the body** (owner, 2027-01-01, choice A): the body plan
   (Decision 0184-10), a body built from its height, mass and sliders (its parts, core
   shapes, surface elements, masses and flesh limits, Decisions 0184-9 and 0184-12), the pose
   solver (Decision 0184-11), and the movement values a body gives (Decision 0184-13).
2. **It depends on `quantities` alone,** with `libm` for its trigonometry (Decision 0184-4),
   and on `form` for the plain data it makes. It never depends on `game-sim`: the solver
   takes a plain input of its own (the capsule's velocity and acceleration, facing, look, on
   the ground or not, the jump's charge), which `game-sim` fills.
3. **The plain shape and pose data goes in `form`**, beside the shapes of terrain: a body's
   shape (its parts' and elements' shapes on their joint tree) and a pose (every joint's
   turn). `view` and `api` carry them without depending on the solver; 4.3's `physics` reads
   the same shapes.
4. **`game-sim` keeps a body per creature,** runs the solver from the capsule's motion each
   tick, and reads the capsule's size and every movement value from the body, never holding
   a copy of its own.
5. **It is headless** and keeps their rules from the PR that creates it (Decision 0080): no
   `unwrap`, `expect`, `panic`, indexing, `HashMap` or `float_cmp` outside tests; 40 lines a
   function and 300 a file; cost stated; an entry in CI's `AREAS`.

## Rationale
Anatomy is a body of rules of its own, larger than movement, and testable without a world.
In its own crate it is tested alone, other body plans (#186) stay in one place, and the
simulation, the view and physics share its data without sharing its solver.

## Alternatives
| Option | Reason rejected |
|---|---|
| B: a module inside `game-sim` | Doubles `game-sim`; `view` and `api` would need its pose types, which they mustn't depend on, so they would sit in `form` regardless |

## Premortem
Six months on, this has failed. Why?
- **`form` becomes a dumping ground.** *Warning sign:* types in `form` that aren't shapes or
  what is seen of them. *Guard:* only plain shape and pose data there; rules in `anatomy`.
- **The seam leaks the other way.** *Warning sign:* `anatomy` depending on `game-sim`.
  *Guard:* point 2's plain input.
- **Two crates disagree on the body.** *Warning sign:* a size in `game-sim` not read from the
  body. *Guard:* point 4.
- **The registration is missed.** *Warning sign:* CI not building `anatomy` when only it
  changes. *Guard:* the test that fails until a new member has an `AREAS` entry.

## Consequences
- The PR that creates it adds it to the workspace, CI's `AREAS`, the headless crates' lint
  settings, and CLAUDE.md's list and layout table.
- `game-sim`, and through it `senses`, `host`, `game` and the binary, build when it changes.
