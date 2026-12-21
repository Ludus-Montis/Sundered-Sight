# Decision 0043: The Claude review judges time and space complexity

- **Status:** accepted
- **Date:** 2026-12-19

> Superseded in part by Decision NNNN: the rule holds for every headless crate, not only `game-sim`.

## Decision
The Claude review in CI (Decision 0007) gains a `complexity` criterion. For code the PR
adds or changes, it names each input that can grow (`n` entities, `c` columns, …) and
gives the cost in time and in space: O(1), O(log n), O(n), O(n log n), O(n·m), O(n^k)
with `k` stated. Space counts what grows with the input, such as a collection built per
call or per tick, or a clone.

In `game-sim`, a cost worse than O(n) fails the review unless a comment at that code, or
the PR body, states the cost and why nothing cheaper fits. A fixed size (the 8 corners
of a cube, 4 columns) is constant, not an input. Other code (spikes, tooling) gets
warnings only, as for the other criteria.

The review reports concerns only: a `complexity` row in its table and one finding per
concern, with the cost, its inputs and a cheaper approach if there is one.

## Rationale
The simulation runs every tick over a world that will grow, so a cost that is fine on a
test room can dominate later. Machines check size and lints but not cost; a reviewer
that names the inputs makes the cost visible when the code is fresh. Failing on any
super-linear cost, unless it is explained, means each one is a deliberate choice with
its reason written down.

## Alternatives

| Option | Reason rejected |
|---|---|
| Fail only when avoidable on a hot path | Needs the reviewer to know what is hot; an explained cost is cheap to write |
| Warn only | Easy to ignore; the verdict wouldn't reflect it |
| Report every changed function's cost | Longer comment for the owner's phone; concerns are what need action |
| Time only | The simulation must also stay bounded in memory |

## Consequences
- `.github/claude-review-prompt.md` has the `complexity` criterion.
- `game-sim` code with a deliberate super-linear cost carries a comment stating it and
  why, e.g. `// O(n log n) in n surfaces: sorted for highest first`.
- The prompt is read from the base commit, so the criterion applies from the first PR
  after this one merges.
