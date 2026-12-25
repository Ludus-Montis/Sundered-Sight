#!/usr/bin/env python3
"""Decision numbers (Decision 0015): a new Decision file is numbered after the PR that adds
it, and no two Decisions share a number.

A Decision is `NNNN-slug.md`, or `NNNN-k-slug.md` when one PR adds several (k = 1, 2, …).
Its identity is `NNNN` or `NNNN-k`; a slug starts with a letter, so the part is never
mistaken for the slug.

Usage: decision_numbers.py <event.json>  (in CI, $GITHUB_EVENT_PATH of a pull_request event)

PR numbers are unique, so two PRs open at once can't take the same number. Decisions from
before this rule keep theirs. A rename isn't a new Decision, so it isn't held to the PR
number. Exit 1 with one line per problem; exit 0 when clean.
"""

import json
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

FOLDER = "docs/decisions/"
PART_AND_SLUG = r"(?:-(\d+))?-[a-z][a-z0-9]*(?:-[a-z0-9]+)*\.md$"
NAME = re.compile(r"^(\d{4})" + PART_AND_SLUG)
PLACEHOLDER = re.compile(r"^NNNN" + PART_AND_SLUG)
"""A Decision written before its PR's number is known; `ci/number_decisions.py` numbers it."""


def decision_names(paths):
    """The file names of `paths` that are in the Decisions folder."""
    return [p[len(FOLDER):] for p in paths if p.startswith(FOLDER) and "/" not in p[len(FOLDER):]]


def problems(added, existing, pr):
    """Problems with the `added` Decision paths of PR `pr`, given every Decision path."""
    return added_problems(added, pr) + duplicate_problems(existing)


def added_problems(added, pr):
    found = []
    for name in decision_names(added):
        match = NAME.match(name)
        if not match:
            found.append(f"{FOLDER}{name}: name it NNNN-slug.md or NNNN-k-slug.md, slug from a letter")
        elif int(match.group(1)) != pr:
            found.append(f"{FOLDER}{name}: a new Decision is numbered after its PR: {pr:04d}-…")
    return found


def duplicate_problems(existing):
    """Two Decisions with one identity, or one number used both whole and in parts."""
    by_identity = defaultdict(list)
    for name in decision_names(existing):
        match = NAME.match(name)
        number, part = (match.group(1), match.group(2)) if match else (name[:4], None)
        by_identity[(number, part)].append(name)
    found = []
    for (number, part), names in sorted(by_identity.items(), key=lambda item: str(item[0])):
        if len(names) > 1:
            found.append(f"Decision {number}{f'-{part}' if part else ''} is used by {', '.join(sorted(names))}")
    whole = {number for number, part in by_identity if part is None}
    for number in sorted(whole & {number for number, part in by_identity if part}):
        names = sorted(n for (num, _), ns in by_identity.items() if num == number for n in ns)
        found.append(f"Decision {number} is used both whole and in parts: {', '.join(names)}")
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
    added = git_lines(root, "diff", "--name-only", "--find-renames", "--diff-filter=A",
                      f"{base}...{head}", "--", FOLDER)
    existing = git_lines(root, "ls-tree", "--name-only", head, FOLDER)
    found = problems(added, existing, event["number"])
    for problem in found:
        print(problem)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
