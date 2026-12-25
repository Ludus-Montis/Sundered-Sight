#!/usr/bin/env python3
"""Doc numbers (Decision 0098): a new spec or Decision is numbered after the issue that
captures it, or after the PR that adds it when it has none, and no two of a kind share one.

Each numbered kind is `NNNN-slug.md`, or `NNNN-k-slug.md` when one issue or PR adds several
(k = 1, 2, …). Its identity is `NNNN` or `NNNN-k`; a slug starts with a letter, so the part
is never mistaken for the slug. A new numbered kind is one more entry in KINDS.

Usage: doc_numbers.py <event.json>  (in CI, $GITHUB_EVENT_PATH of a pull_request event)

The issues a PR may number after are those its body links with a closing or referring
keyword (`Closes #84`, `Refs #88`). Issues and PRs share one sequence, so two open PRs can't
take the same number. Docs from before this rule keep theirs. A rename isn't a new doc, so
it isn't held to the number. Exit 1 with one line per problem; exit 0 when clean.
"""

import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path
from typing import NamedTuple


class Kind(NamedTuple):
    name: str
    folder: str
    word: str
    """How prose refers to one, as a regex: `Decision 0098`, `spec 0084`."""


KINDS = (
    Kind("Decision", "docs/decisions/", r"Decisions?"),
    Kind("spec", "specs/", r"[Ss]pecs?"),
)
PART_AND_SLUG = r"(?:-(\d+))?-[a-z][a-z0-9]*(?:-[a-z0-9]+)*\.md$"
NAME = re.compile(r"^(\d{4})" + PART_AND_SLUG)
PLACEHOLDER = re.compile(r"^NNNN" + PART_AND_SLUG)
"""A doc written before its number is known; `ci/number_docs.py` numbers it."""
LINK = re.compile(r"\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?|refs?):?\s+#(\d+)", re.IGNORECASE)


def linked_issues(body):
    """The issue numbers a PR body links with a closing or referring keyword."""
    return {int(number) for number in LINK.findall(body or "")}


def names_in(folder, paths):
    """The file names of `paths` directly in `folder`."""
    return [p[len(folder):] for p in paths if p.startswith(folder) and "/" not in p[len(folder):]]


def problems(added, existing, allowed):
    """Problems with the `added` doc paths, given every doc path and the numbers allowed."""
    found = []
    for kind in KINDS:
        found += added_problems(kind, names_in(kind.folder, added), allowed)
        found += duplicate_problems(kind, names_in(kind.folder, existing))
    return found


def added_problems(kind, names, allowed):
    numbers = " or ".join(f"{n:04d}" for n in sorted(allowed))
    found = []
    for name in names:
        match = NAME.match(name)
        if not match:
            found.append(f"{kind.folder}{name}: name it NNNN-slug.md or NNNN-k-slug.md, slug from a letter")
        elif int(match.group(1)) not in allowed:
            found.append(f"{kind.folder}{name}: a new {kind.name} is numbered after its issue or PR: {numbers}-…")
    return found


def duplicate_problems(kind, names):
    """Two docs of a kind with one identity, or one number used both whole and in parts."""
    by_identity = defaultdict(list)
    for name in names:
        match = NAME.match(name)
        number, part = (match.group(1), match.group(2)) if match else (name[:4], None)
        by_identity[(number, part)].append(name)
    found = []
    for (number, part), same in sorted(by_identity.items(), key=lambda item: str(item[0])):
        if len(same) > 1:
            found.append(f"{kind.name} {number}{f'-{part}' if part else ''} is used by {', '.join(sorted(same))}")
    whole = {number for number, part in by_identity if part is None}
    for number in sorted(whole & {number for number, part in by_identity if part}):
        same = sorted(n for (num, _), ns in by_identity.items() if num == number for n in ns)
        found.append(f"{kind.name} {number} is used both whole and in parts: {', '.join(same)}")
    return found


def git_lines(root, *args):
    output = subprocess.run(
        ["git", *args], cwd=root, check=True, capture_output=True, text=True
    ).stdout
    return [line for line in output.splitlines() if line]


def main(argv, root=None):
    root = Path.cwd() if root is None else root
    event = json.loads(Path(argv[0]).read_text())
    base = event["pull_request"]["base"]["sha"]
    head = event["pull_request"]["head"]["sha"]
    folders = [kind.folder for kind in KINDS]
    added = git_lines(root, "diff", "--name-only", "--find-renames", "--diff-filter=A",
                      f"{base}...{head}", "--", *folders)
    existing = git_lines(root, "ls-tree", "--name-only", head, *folders)
    allowed = {event["number"]} | linked_issues(event["pull_request"].get("body"))
    found = problems(added, existing, allowed)
    for problem in found:
        print(problem)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
