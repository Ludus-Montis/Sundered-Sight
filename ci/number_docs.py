#!/usr/bin/env python3
"""Number a PR's docs (Decision 0098): rename each placeholder `NNNN-slug.md` or
`NNNN-k-slug.md` spec or Decision to the given number, zero-padded (the issue that
captures them, or the PR when there is none), and rewrite the references to them in
`CLAUDE.md`, `docs/` and `specs/`.

Usage: number_docs.py <issue-or-pr-number>   (from the repository root)

Only references to the renamed files change: their file names, `Decision NNNN` or
`spec NNNN` when a whole placeholder of that kind was renamed, and `NNNN-k` for each
renamed part k. The convention's own examples (`NNNN-slug.md`, `NNNN-k-…`, a bare `NNNN`)
stay, and the Decisions that describe the convention are never touched. Refuses (exit 1,
nothing changed) if a renamed file would replace one that exists; does nothing if there
are no placeholders. An OS error part way (a file that can't be written) stops it with some
files done: run it in a clean checkout, so `git restore` and `git clean` can undo that.
"""

import re
import sys
from pathlib import Path

from doc_numbers import KINDS, PLACEHOLDER

CONVENTION = ("docs/decisions/0015-*.md", "docs/decisions/0098-*.md")


def placeholders(root):
    """(kind, path) for each placeholder doc, in folder then name order."""
    return [
        (kind, path)
        for kind in KINDS
        for path in sorted((root / kind.folder).glob("NNNN-*.md"))
        if PLACEHOLDER.match(path.name)
    ]


def numbered(path, number):
    return path.with_name(number + path.name[4:])


def substitutions(found, number):
    """(pattern, replacement) pairs that rewrite references to `found` and nothing else."""
    subs = [(re.compile(re.escape(path.stem)), number + path.stem[4:]) for _, path in found]
    parts = sorted({part for _, path in found if (part := PLACEHOLDER.match(path.name).group(1))})
    if parts:
        subs.append((re.compile(rf"(?<![\w-])NNNN-({'|'.join(parts)})(?![\w-])"), number + r"-\1"))
    for word in sorted({kind.word for kind, path in found if PLACEHOLDER.match(path.name).group(1) is None}):
        subs.append((re.compile(rf"\b({word}) NNNN(?![\w-])"), r"\g<1> " + number))
    return subs


def documents(root):
    """Files that may refer to a doc, without the Decisions that describe the convention."""
    convention = {path for pattern in CONVENTION for path in root.glob(pattern)}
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


def parse_number(argv):
    """The zero-padded number from the command line, or None if it isn't one."""
    if len(argv) != 1 or not argv[0].isdigit() or not 0 < int(argv[0]) < 10000:
        return None
    return f"{int(argv[0]):04d}"


def main(argv, root=None):
    root = Path.cwd() if root is None else Path(root)
    number = parse_number(argv)
    if number is None:
        print("usage: number_docs.py <issue-or-pr-number>  (1 to 9999)")
        return 2
    found = placeholders(root)
    if not found:
        print("no placeholder specs or Decisions: nothing to do")
        return 0
    taken = [path for _, path in found if numbered(path, number).exists()]
    for path in taken:
        print(f"refused: {numbered(path, number).relative_to(root).as_posix()} already exists")
    if taken:
        return 1
    subs = substitutions(found, number)
    for kind, path in found:
        path.rename(numbered(path, number))
        print(f"renamed {kind.folder}{path.name} -> {numbered(path, number).name}")
    for path in documents(root):
        if rewrite(path, subs):
            print(f"rewrote {path.relative_to(root).as_posix()}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
