#!/usr/bin/env python3
"""PR lint: the title is a Conventional Commit and the head branch a Conventional Branch.

Usage: pr_lint.py <event.json>  (in CI, $GITHUB_EVENT_PATH of a pull_request event)

The title becomes the squash commit and the changelog line (cliff.toml), so it must parse.
Commits on the branch are checked separately by `committed` (committed.toml). Adapted from
Abhelm's `xtask pr-lint`. Exit 1 with one line per problem; exit 0 when clean.
"""

import json
import re
import sys
from pathlib import Path

COMMIT_TYPES = (
    "feat", "fix", "docs", "style", "refactor", "perf", "test", "build", "ci", "chore", "revert",
)
TITLE = re.compile(
    r"^(?P<type>[a-z]+)(\((?P<scope>[^()\s]+)\))?!?: (?P<summary>.*\S.*)$"
)
BRANCH = re.compile(r"^(feature|fix|bugfix|hotfix|release|chore)/[a-z0-9]+(-[a-z0-9]+)*$")
DEPENDABOT = re.compile(r"^dependabot/.+$")


def title_problem(title):
    match = TITLE.match(title)
    if match and match["type"] in COMMIT_TYPES:
        return None
    return f"title `{title}` is not a Conventional Commit (`type(scope): summary`)"


def branch_problem(branch):
    if BRANCH.match(branch) or DEPENDABOT.match(branch):
        return None
    return (
        f"branch `{branch}` is not a Conventional Branch "
        "(feature/, fix/, bugfix/, hotfix/, release/ or chore/, then kebab-case)"
    )


def check(event_path):
    """Every problem with the PR in the event file, title first."""
    pull_request = json.loads(Path(event_path).read_text())["pull_request"]
    found = [
        title_problem(pull_request["title"]),
        branch_problem(pull_request["head"]["ref"]),
    ]
    return [problem for problem in found if problem]


def main(argv):
    if len(argv) != 2:
        print("usage: pr_lint.py <event.json>", file=sys.stderr)
        return 2
    found = check(argv[1])
    for problem in found:
        print(f"::error::{problem}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
