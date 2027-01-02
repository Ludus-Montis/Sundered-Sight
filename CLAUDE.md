# Sundered-Sight

A single-player, simulation-driven RPG in Rust: **the player sees the world as their
character understands it, never as it is.** The vision, pillars and original plan are in
`docs/handover-2026-12.md` (sections 1–11); the current route is `docs/roadmap.md`; settled
choices are in `docs/decisions/`.

This is a hands-on project: the owner writes code here to keep their skills sharp and to
enjoy it. The agent pairs, reviews and automates bookkeeping; it doesn't take over the
code. Each step, the owner says who writes the tests and who writes the implementation.

## Non-negotiables
- **Test-driven, red → green → refactor.** Agree the behaviour and acceptance criteria,
  write the tests, run them and see them fail *for the expected reason*, then the minimum
  code, then refactor. In the red phase, never sneak in production code. Tests check
  observable behaviour and domain rules, not internals. Pure Rust tests; no engine needed
  to test a simulation rule.
- **Two places for tests.** A spec's acceptance tests go in `<crate>/tests/<area>.rs`,
  written up front against the public API only, so they don't presume a module layout.
  Unit tests written while implementing (private helpers, internal edge cases) sit beside
  their file as `x.tests.rs`, included from `x.rs` with
  `#[cfg(test)] #[path = "x.tests.rs"] mod tests;`.
- **Playable slices over infrastructure.** Every few steps should end in something the
  owner can run and see. Don't build what the next slice doesn't need.
- **The simulation is engine-independent.** The headless crates (`game-sim` now, and
  those Decisions 0020-1, 0086-1, 0095-2, 0108-3, 0112-2, 0169-6 and 0184-15 and spec 0006 add:
  `quantities`, `sense-kind`, `form`, `anatomy`, `body-file`, `surface`, `observation`, `senses`, `view`, `perception`, `api`, `host`, and `game` in `apps/`) never depend on Bevy, Fyrox or any frontend. Frontends will get observations through an
  API layer, never truth. The rules below that name the headless crates hold for each from
  the PR that creates it (Decision 0080).
- **Space:** entities have continuous X/Y/Z positions; terrain is discretised and
  volumetric behind a simulation-owned `Terrain` interface (private storage, no voxel
  indices leak). Grid cells are not entity positions. Physical elevation is not a
  conceptual plane.
- **Simulation code doesn't panic and stays deterministic.** The headless crates deny
  `unwrap`/`expect`/`panic`/indexing/`HashMap`/`float_cmp` outside tests (their
  `Cargo.toml`, `clippy.toml`). Return a `Result` or make bad states unrepresentable; a
  justified exception uses `#[expect(lint, reason = "…")]`.
- **Size:** in the headless crates, at most 40 lines per function and 300 per source file
  (test files exempt); `clippy.toml` and `ci/size_check.py` check them (Decisions 0006,
  0080).
- **One public type per file** (Decision 0242): in the headless crates, a source file
  declares at most one `pub` struct, enum or trait, error enums included, and is named after
  it in snake case. `pub(crate)` and private types may sit beside the code they serve; test
  files are exempt.
- **DRY and SOLID.** Each rule lives in one place; each function, type and module does one
  thing its name says. A Claude review in CI judges them when a PR is ready for review
  (Decision 0007): one comment and an advisory `ai-review:` label.
- **Cost is stated.** In the headless crates, code that costs more than linear time or
  space in an input that can grow says why in a comment; the Claude review fails it otherwise
  (Decision 0043).
- **Units are types.** Distances, durations and so on are newtypes, not bare floats with a
  unit in the name.
- **Ask before deciding design.** Where the plan says a choice needs discussion (e.g. f64
  vs fixed point), lay out the options and a recommendation, and let the owner choose.
  First run a premortem on the recommended option, and on any option the owner leans
  towards: suppose it was chosen and has failed six months on, and say why, each reason
  with its warning sign (Decision 0103). A choice they make goes in `docs/decisions/`,
  numbered as below, with that premortem as its `## Premortem` section (a choice
  settled in a spec keeps its main risks in a line or two). Decisions are
  append-only: a change is a new Decision that supersedes the old, which gets only a
  `> Superseded by …` line.
- **A numbered doc takes its issue's number** (Decision 0098). Specs, Decisions and any
  numbered kind added later are `NNNN-slug.md` (`NNNN-k-…` for several of a kind), `NNNN`
  being the issue that captures them, or the PR that adds them when there is none: then
  open it as a draft first to learn the number. The PR body links the issue (`Closes #N`
  or `Refs #N`); `ci/number_docs.py <number>` renames placeholders and their references.
- **No speculative features.** Speculative means not settled with the owner: what a step's
  settled choices name is in scope, and a piece nothing reads yet has an issue naming the
  rule that will (Decision 0130-6). Whole systems no step has settled (planes,
  manifestation, fluids, collapse and so on) wait until a slice needs them.
- **Throwaway code says so.** Code meant to be replaced starts with a
  `THROWAWAY until <step>: <what replaces it>` comment, in the file's own comment syntax,
  so the step that replaces it finds it all with one search.

## Working with the owner
- **Who writes what is asked at the start of each step, and kept to.** When the owner
  writes the code, the agent breaks the work down, answers questions and reviews what they
  push. It writes code only when asked to ("make the changes for me").
- **One question at a time.** A choice comes with its options, their trade-offs and a
  recommendation.
- **Coaching when asked:** questions and pointers to the right API, not the answer, until
  the owner asks for the answer.
- **Code shown, not paraphrased,** when walking through a change.
- **Costs include allocation.** Say what code costs per tick and per frame, allocation
  included, and prefer reusing a buffer to allocating each call when it's no harder.
- **The owner's unfinished code is left alone.** When a hook flags it, say so briefly and
  don't fix it.
- **Fields, getters and enums:** a type with a rule to protect (an invariant, a range)
  keeps its fields private behind getters; plain data has public fields; an enum is matched
  by pattern, not wrapped in query methods.

## Layout
| Path | What |
|---|---|
| `crates/game-sim` | Headless simulation: world truth and rules |
| `crates/quantities` | Units and spatial types shared by the headless crates (Decision 0020-1) |
| `crates/sense-kind` | Which sense: the one list of senses, below the simulation so it can keep abilities by sense; `form` re-exports it (Decision 0169-6) |
| `crates/form` | The shapes of things and what is seen of them: terrain regions, sampled volumes and their palettes of features, perceived colour (Decisions 0108-3, 0110-1) |
| `crates/anatomy` | A body: its plan, a body built from its sliders, its flesh limits, the values it gives movement, and its intended pose (Decision 0184-15) |
| `crates/body-file` | The body plan's content format: `content/base/body.json5` into `anatomy`'s plan, for `game` and, as a dev-dependency, the headless crates' tests (spec 0184, 4.2) |
| `crates/mesh-cases` | Benchmark terrain for the mesher, as sampled volumes, and the checks a mesh of them must pass; test and benchmark support only (spec 0006, 3a.6) |
| `crates/surface` | The terrain mesher: a region's sampled volume as a plain, engine-free surface of quads, by Dual Contouring (Decision 0117-1; spec 0006, 3a.6 spike C) |
| `crates/observation` | Evidence from the senses, between `game-sim` and perception (Decisions 0020-1, 0021-1) |
| `crates/senses` | The senses: read `game-sim`'s state and make observations (Decision 0086-1) |
| `crates/view` | The character's view as shared data: beliefs and their ids (Decision 0095-2) |
| `crates/perception` | One character's beliefs, from observations; never the truth (Decision 0020-1) |
| `crates/api` | The session a frontend drives: commands and time in, updates out (Decision 0020-2) |
| `crates/host` | Hosts one player's session: steps the world, runs senses and perception, tells the frontend what to draw |
| `frontends/bevy-client` | The Bevy client: draws what an `api::Session` sends, never the world (Decisions 0112-1, 0112-2) |
| `apps/game` | Builds the session (the room, the character, the world) and runs a frontend through `api::Frontend`; headless |
| `apps/sundered-sight` | The binary: the one place that names a frontend (`cargo run -p sundered-sight`) |
| `content/` | The game's content as JSON5, read by `game` at start: materials, appearances, the room and the character (Decision 0109-1) |
| `engines/fyrox-spike` | Fyrox spike: its **own** workspace, use `--manifest-path` |
| `specs/` | One per slice or feature: requirements, acceptance criteria, open questions; `NNNN-slug.md` numbered after its issue (Decision 0098) |
| `docs/decisions/` | One file per settled choice, `NNNN-slug.md` numbered after its issue, or the PR that adds it when there is none; `NNNN-k-slug.md` when several share a number (Decision 0098) |
| `docs/handover-2026-12.md` | The plan carried over from the previous agent |
| `docs/roadmap.md` | The current order of slices, revising the handover's Steps; future work lives in issues labelled `captured`, `deferred` or `proposal` |

## Checks
Automated, so nobody runs them by hand to stay honest:
- **CI** (`.github/workflows/ci.yml`): fmt, workflow lint and tooling tests always; clippy
  `-D warnings` and tests per area, only for areas a PR touches (`ci/changed_areas.py`:
  a docs-only PR builds no Rust; a sim change also builds the crates that use it, `senses`,
  `host`, `game` and the binary). Rust jobs use the lean `ci` profile and save their cache even
  when they fail. A new workspace member needs an entry in `AREAS`; a test fails until it has
  one.
- **Mutation testing** (`.github/workflows/mutants.yml`, Decision 0008): on a ready PR
  that changes a headless crate's sources, `cargo-mutants` mutates the changed code and
  lists each mutant no test caught in one sticky comment. Advisory: answer each with a test
  or a note that it is equivalent.
- **pre-commit** (`pre-commit install`): fmt, clippy, the headless crates' tests, typos,
  taplo, conventional commit messages.
- **Claude hooks** (`.claude/settings.json`): rustfmt after each edit; fmt + clippy on
  changed crates before an agent stops.
- **Cloud sessions compile only the headless crates** (`guard_session_builds.py` blocks
  the rest). Bevy, Fyrox and whole-workspace builds belong to CI and the owner's machine.
- **New hooks may not apply at once.** A session that edits `.claude/settings.json` can
  pick its new hooks up later rather than straight away: run a new hook by hand until
  you've seen it fire.

By hand when you want them:
```sh
cargo test -p game-sim                 # fast: the simulation only
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p sundered-sight            # the game
cargo check --manifest-path engines/fyrox-spike/Cargo.toml --workspace
```
On Linux, Bevy needs `libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev`.

## Branches, commits, PRs
Conventions adapted from Abhelm's AI dev kit; machines check them, so nobody has to.
- **Nothing lands on `main` directly.** Work goes on a
  [Conventional Branch](https://conventionalbranch.org/) from `main`: `feature/`, `fix/`,
  `chore/` (also `bugfix/`, `hotfix/`, `release/`) plus kebab-case. The prefix follows the
  diff: new capability is `feature/`, broken behaviour `fix/`, tooling/process/docs
  `chore/`. A cloud session's assigned `claude/…` branch is not one: branch from `main` and
  push that (`guard_git_branch.py` blocks the rest).
- **One step per PR**, reviewable in one sitting. A spec's red tests and the code that
  turns them green share a `feature/` branch; its PR stays a draft until green.
- **Commits and PR titles are [Conventional Commits](https://www.conventionalcommits.org/)**
  and the type matches the diff (no `fix:` that adds an API). PRs are squash-merged, so the
  title becomes the commit and the changelog line (git-cliff; never edit the changelog by
  hand). A red-phase commit is `test: …`.
- **The owner merges.** An agent opens the PR (using `.github/pull_request_template.md`)
  and stops; it never merges or enables auto-merge.
- **Stacked PRs** are brought up to date by merging the base in, never by rebase or
  force-push. The owner merges a stack bottom-up, each into `main`.
- **Merging releases** (Decision 0004, `.github/workflows/release.yml`). A `feat`, `fix`,
  `perf` or breaking merge to `main` becomes a semantic version: a tag and a GitHub
  Release with its own notes, the full changelog, and playable Windows and Linux zips.
  Other types release nothing. A PR that changes the game's build inputs builds the same
  zips as workflow artifacts, to play before merging; a binary whose inputs haven't
  changed is re-packaged, never rebuilt (`ci/release/build_key.py`). Never tag or edit a changelog by hand; 1.0.0 is the
  owner's call.
- **Checked by:** `committed` (pre-commit and `pr-lint.yml`, every commit), `ci/pr_lint.py`
  (title and branch), `guard_git_branch.py` (agent commits and pushes).
