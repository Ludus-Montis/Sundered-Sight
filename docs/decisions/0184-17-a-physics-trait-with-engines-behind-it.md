# Decision 0184-17: Physics is a trait written from the simulation's side, with each engine in a crate of its own

- **Status:** accepted
- **Date:** 2027-01-02
- **Supersedes:** in part, Decision 0184-2 point 1 (`physics` no longer holds the engine) and
  Decision 0184-3 point 1 (Rapier is adapted in `physics-rapier`, not `physics`)

## Decision
1. **`physics` holds a trait and its plain data, and no engine** (owner, 2027-01-02, choice
   B2). The trait is what the simulation needs of physics: the parts and joints at setup; each
   tick the hips, the joints' targets and any impulses in; the actual pose and the contacts by
   part out; the terrain given as sampled volumes (Decision 0184-8). Its types are in the
   simulation's units (`quantities`), never an engine's.
2. **Each engine is a crate of its own that implements the trait:** `physics-rapier` now
   (Decision 0184-3); an engine of our own (#187) would be another, beside it.
3. **`game-sim` depends on `physics` alone** and cannot see an engine. The engine is chosen
   where the session is built (`host` or `game`), as `apps/sundered-sight` is the one place
   that names a frontend.
4. **The trait is written first, in spec 0184's 4.3, from the simulation's needs and #187's
   creature-first scope,** before `physics-rapier` has a line of code. Where Rapier doesn't fit
   it, the adapter does the work; a change to the trait names the simulation need behind it.
5. **A second implementation from the start: a scripted engine for `game-sim`'s tests,** giving
   set poses and contacts, so balance, stumbling and knockdown are tested in pure Rust with no
   engine running (CLAUDE.md). The real engine's behaviour is tested against the trait, so the
   same tests are #187's bar.
6. **Decision 0184-2's other points stand:** plain data across, facts out and rules kept in
   `game-sim`, reused buffers, the determinism job, the headless crates' rules for both crates.

## Rationale
An engine of our own would exist because Rapier didn't fit; an API grown from Rapier's adapter
would carry Rapier's shape into it (owner). Writing the trait from the simulation's side, and
giving it a second, very different implementation that tests read, keeps it ours. A crate per
engine makes the compiler enforce that `game-sim` never reaches Rapier, keeps Rapier's compile
weight off the simulation's tests, and mirrors how frontends plug in through `api::Frontend`.

## Alternatives
| Option | Reason rejected |
|---|---|
| A: a concrete plain-data API, a trait added when #187 arrives | Nothing pushes back against Rapier's shape until a second engine exists, and by then the API has grown around Rapier (owner) |
| B1: the trait and Rapier in one crate | Rapier compiles into every `game-sim` build and its types are one `use` away from the simulation |
| C: a trait crate plus an engine crate per engine, the trait crate named `physics-api` | The same shape as B2 under another name; `physics` is already the name the Decisions use |

## Premortem
Six months on, this has failed. Why?
- **The trait came out Rapier-shaped anyway,** the adapter written early and the trait bent to
  fit. *Warning sign:* a trait method or type that only makes sense in Rapier's terms (handles,
  islands, multibody versus impulse joints), or the scripted engine needing awkward stubs.
  *Guard:* point 4.
- **The scripted engine drifted from reality:** `game-sim`'s tests pass while play misbehaves.
  *Warning sign:* a balance rule green in `game-sim` and wrong in the game. *Guard:* each rule
  also has an acceptance test on `physics-rapier` where the session is built; the scripted
  engine tests the rules, the real one the physics.
- **Generics spread through the simulation.** *Warning sign:* `World<P>` across `game-sim`'s
  signatures. *Then:* a `Box<dyn …>` behind one field of the world; settled as its own question.
- **The wiring outgrew the benefit.** *Warning sign:* every 4.3 PR touching three crates for
  one change. *Guard:* the trait is agreed up front, so most PRs change one side of it.

## Consequences
- 4.3's first PR adds `physics` and `physics-rapier` to the headless crates in CLAUDE.md, to
  `AREAS` and to the session build guard.
- What Decisions 0184-3, 0184-4 and 0184-8 put in `physics` (the `rapier3d` dependency,
  `enhanced-determinism`, the dependency on `surface`) goes in `physics-rapier`; the terrain as
  sampled volumes stays in the trait.
- #187 gains a fixed target: a crate implementing `physics`'s trait, passing its tests.
