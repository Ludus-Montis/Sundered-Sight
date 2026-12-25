#!/usr/bin/env python3
"""Number a PR's Decisions (Decision 0015): rename each placeholder `NNNN-slug.md` or
`NNNN-k-slug.md` in the Decisions folder to the PR's zero-padded number, and rewrite the
references to them in `CLAUDE.md`, `docs/` and `specs/`.

Usage: number_decisions.py <pr-number>   (from the repository root)

Only references to the renamed files change: their file names, `Decision NNNN` when a whole
placeholder was renamed, and `NNNN-k` for each renamed part k. The convention's own
examples (`NNNN-slug.md`, `NNNN-k-…`, a bare `NNNN`) stay, and Decision 0015, which
describes the convention, is never touched. Refuses (exit 1, nothing changed) if a renamed
file would replace one that exists; does nothing if there are no placeholders.
"""

import re
import sys
from pathlib import Path

from decision_numbers import FOLDER, PLACEHOLDER

CONVENTION = "0015-*.md"


def placeholders(root):
    """The placeholder Decision files, in name order."""
    return sorted(p for p in (root / FOLDER).glob("NNNN-*.md") if PLACEHOLDER.match(p.name))


def clashes(files, number):
    """The renamed files that would replace an existing one."""
    return [f for f in files if f.with_name(number + f.name[4:]).exists()]


def substitutions(files, number):
    """(pattern, replacement) pairs that rewrite references to `files` and nothing else."""
    found = [(re.compile(re.escape(f.stem)), number + f.stem[4:]) for f in files]
    parts = sorted({m.group(1) for f in files if (m := PLACEHOLDER.match(f.name)).group(1)})
    if parts:
        part = "|".join(parts)
        found.append((re.compile(rf"(?<![\w-])NNNN-({part})(?![\w-])"), number + r"-\1"))
    if any(PLACEHOLDER.match(f.name).group(1) is None for f in files):
        found.append((re.compile(r"\b(Decisions? )NNNN(?![\w-])"), r"\g<1>" + number))
    return found


def documents(root):
    """Files that may refer to a Decision, without the convention's own Decision."""
    convention = set((root / FOLDER).glob(CONVENTION))
    candidates = [root / "CLAUDE.md", *(root / "docs").rglob("*.md"), *(root / "specs").rglob("*.md")]
    return sorted(p for p in candidates if p.is_file() and p not in convention)


def rewrite(path, subs):
    """Apply `subs` to the file at `path`; True if it changed."""
    before = path.read_text()
    after = before
    for pattern, replacement in subs:
        after = pattern.sub(replacement, after)
    if after != before:
        path.write_text(after)
    return after != before


def main(argv, root=None):
    root = Path.cwd() if root is None else Path(root)
    if len(argv) != 1 or not argv[0].isdigit() or not 0 < int(argv[0]) < 10000:
        print("usage: number_decisions.py <pr-number>  (1 to 9999)")
        return 2
    number = f"{int(argv[0]):04d}"
    files = placeholders(root)
    if not files:
        print(f"no placeholder Decisions in {FOLDER}: nothing to do")
        return 0
    taken = clashes(files, number)
    for f in taken:
        print(f"refused: {FOLDER}{number + f.name[4:]} already exists")
    if taken:
        return 1
    subs = substitutions(files, number)
    for f in files:
        f.rename(f.with_name(number + f.name[4:]))
        print(f"renamed {FOLDER}{f.name} -> {number + f.name[4:]}")
    for path in documents(root):
        if rewrite(path, subs):
            print(f"rewrote {path.relative_to(root).as_posix()}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
