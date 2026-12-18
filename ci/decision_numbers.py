#!/usr/bin/env python3
"""Decision numbers (Decision 0015): a new Decision file is numbered after the PR that adds
it, and no two Decisions share a number.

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
NAME = re.compile(r"^(\d{4})-[a-z0-9]+(-[a-z0-9]+)*\.md$")


def decision_names(paths):
    """The file names of `paths` that are in the Decisions folder."""
    return [p[len(FOLDER):] for p in paths if p.startswith(FOLDER) and "/" not in p[len(FOLDER):]]


def problems(added, existing, pr):
    """Problems with the `added` Decision paths of PR `pr`, given every Decision path."""
    found = []
    for name in decision_names(added):
        match = NAME.match(name)
        if not match:
            found.append(f"{FOLDER}{name}: name it NNNN-kebab-case-slug.md")
        elif int(match.group(1)) != pr:
            found.append(f"{FOLDER}{name}: a new Decision is numbered after its PR: {pr:04d}-…")
    by_number = defaultdict(list)
    for name in decision_names(existing):
        by_number[name[:4]].append(name)
    for number, names in sorted(by_number.items()):
        if len(names) > 1:
            found.append(f"Decision {number} is used by {', '.join(sorted(names))}")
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
