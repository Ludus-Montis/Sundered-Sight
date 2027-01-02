# Decision 0242: One public type per file, named after the type

- **Status:** accepted
- **Date:** 2027-01-02
- **Supersedes:** none

## Decision
In the headless crates, a source file declares at most one `pub` struct, enum or trait, and is
named after it in snake case: `JointLimits` belongs in `joint_limits.rs` (owner, 2027-01-02). An
error enum is a type like any other, so `BuildError` belongs in `build_error.rs`.

- `pub(crate)` and private types may sit beside the code they serve.
- A file with no public type is named for what it does.
- Test files are exempt.

New and moved code follows this now. Files that already break it are technical debt, listed in
#242, and don't have to be split by a PR that only edits them.

## Rationale
A type should be findable by its file name. Most of the code already worked this way, but nothing
wrote it down, and slice 4.2 added eight files with several public types: nothing says
`JointLimits` is in `plan_part.rs`. Helpers stay exempt because they are read with the code that
uses them, and splitting them would scatter a single job over several files.

## Alternatives
| Option | Reason rejected |
|---|---|
| Leave it a habit | It already slipped, in 19 headless files |
| Let an error enum share its type's file | Two rules to remember, and `plan_error.rs` and others are already apart |
| Count `pub(crate)` types too | Scatters small helpers used in one place |
| Cover the Bevy client too | A plugin and its components are often read together |
| Split every file first | Holds the convention up behind a large move; #242 tracks it |

## Premortem
Six months on, this has failed. Why?
- **Files kept gathering types, as no machine checks it.** *Warning sign:* a new headless file
  with two public types reaches `main`. *Then:* a check beside `ci/size_check.py`, which #242
  suggests once the old files are split.
- **The old files were never split, and new code copied them.** *Warning sign:* #242's list is
  untouched when slice 4 ends.
- **Types were made `pub(crate)`, or squeezed into one, to dodge a file.** *Warning sign:* a
  review finds a type whose visibility or shape only the file count explains.
- **Tiny files made a module harder to read as a whole.** *Warning sign:* a folder of files of a
  few lines each that are always opened together. Accepted: the module's re-exports list them.

## Consequences
- `CLAUDE.md` states the rule, so the Claude review judges it under `decisions-honoured`.
- Public paths don't change when a file is split: its module re-exports the types.
