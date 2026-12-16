"""Commit rules, read from committed.toml: the one place they are set.

`committed` checks commits (pre-commit and pr-lint.yml); pr_lint.py checks PR titles, which
become squash commits; guard_commit_messages.py checks an agent's commits before a push.
All three use these rules, and ci/test_commit_rules.py checks cliff.toml handles every type.
This checker covers the header's shape, type, summary and length; `committed`, where
installed, adds its own checks (such as an imperative subject).
"""

import re
import tomllib
from dataclasses import dataclass
from pathlib import Path

HEADER = re.compile(r"^(?P<type>[a-z]+)(\((?P<scope>[^()\s]+)\))?!?: (?P<summary>.*)$")


@dataclass(frozen=True)
class Rules:
    types: tuple
    subject_length: int


def load(root):
    """The rules in `root`/committed.toml. Its allowed_types must be listed explicitly:
    committed's built-in default leaves out `ci`, `build` and `revert`."""
    config = tomllib.loads((Path(root) / "committed.toml").read_text())
    if "allowed_types" not in config:
        raise ValueError("committed.toml must list allowed_types explicitly")
    return Rules(types=tuple(config["allowed_types"]), subject_length=config["subject_length"])


def subject_problems(subject, rules):
    """Why `subject` (a commit's first line, or a PR title) breaks the rules; [] if none."""
    found = []
    match = HEADER.match(subject)
    if not match:
        found.append(f"`{subject}` is not a Conventional Commit header (`type(scope): summary`)")
    elif match["type"] not in rules.types:
        found.append(f"type `{match['type']}` is not one of {', '.join(rules.types)}")
    if match:
        summary = match["summary"]
        if not summary.strip():
            found.append(f"`{subject}` has an empty summary")
        elif summary[0].isupper():
            found.append(f"`{subject}`: the summary starts with a capital letter")
        elif summary.rstrip()[-1] in ".!?,;:":
            found.append(f"`{subject}`: the summary ends with punctuation")
    if len(subject) > rules.subject_length:
        found.append(
            f"`{subject}` is {len(subject)} characters; the limit is {rules.subject_length}"
        )
    return found
