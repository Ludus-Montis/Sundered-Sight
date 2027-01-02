# Decision 0184-2: The physics engine is adapted in a crate of its own

- **Status:** accepted
- **Date:** 2026-12-31
- **Supersedes:** none (takes up #51 in part; which engine is a Decision of its own)

> Superseded in part by Decision 0184-17: point 1, `physics` holds a trait and no engine; each engine is a crate of its own.

## Decision
1. **A new headless crate, `physics`, adapts the physics engine** (owner, 2026-12-31, choice
   A). `game-sim` depends on it; no type of the engine's leaves it. It arrives with 4.3, as
   Decision 0157-2 says; 4.1's capsule is the simulation's own kinematic movement.
2. **What crosses is plain data in the simulation's units:** the parts' shapes and joints
   at setup; each tick, the hips' place and facing (a kinematic body the engine can't push),
   the joints' targets from the intended pose and any impulses on parts; back, the actual
   pose and the contacts by part. The exact API is 4.3's.
3. **The rules stay in `game-sim`:** balance, being steady, staggered, down or getting up,
   and what a hit does. `physics` reports facts (contacts, impulses, the pose) and decides
   nothing: no rule runs in the engine's callbacks.
4. **Determinism is tested on every platform released** (Decision 0157-2's premortem): a CI
   job runs one scripted scene on Linux and Windows and compares a hash of the parts' poses
   each tick.
5. **`physics` follows the headless crates' rules** (CLAUDE.md; Decision 0080) from the PR
   that creates it: no panics, no `HashMap`, the size limits, the cost stated. They bind our
   code, not the engine's.
6. **Buffers across the boundary are reused,** so a tick allocates nothing once warmed up.

## Rationale
One crate keeps the engine swappable and upgradable in one place, keeps its compile weight
off `cargo test -p game-sim`, and lets the rig be tested without a world. Facts out and rules
in keep outcomes the simulation's (#28: an engine "never deciding the rules").

## Alternatives
| Option | Reason rejected |
|---|---|
| The engine inside `game-sim`, in a private module | Its compile weight on every simulation build; swapping it touches the world; its types tempt direct use |
| Our own solver for powered joints | A large piece of work before 4.3 shows anything |

## Premortem
Six months on, this has failed. Why?
- **Not deterministic across platforms.** *Warning sign:* the determinism job's hashes differ
  between Linux and Windows. *Then:* fix the order of steps and inputs, or narrow the float
  path.
- **Rules crept into the adapter.** *Warning sign:* code in `physics` deciding damage or
  balance. *Guard:* it returns facts, and `game-sim` judges them.
- **The boundary cost too much.** *Warning sign:* tick times well above Decision 0157-2's
  trial. *Guard:* reused buffers, measured in 4.3.
- **An engine upgrade broke the tuning.** *Warning sign:* a version bump changes the stumble
  and knockdown tests. *Guard:* the version pinned, and upgraded in its own PR.

## Consequences
- `physics` joins the headless crates in CLAUDE.md, `AREAS` and the session build guard in
  4.3's first PR.
- Which engine it adapts is settled separately, before 4.3.
