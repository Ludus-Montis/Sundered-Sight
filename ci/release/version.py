#!/usr/bin/env python3
"""Whether `main` has something to release, and its next semantic version (Decision 0004).

Usage: version.py plan
  Reads the latest `vMAJOR.MINOR.PATCH` tag on HEAD and the commits since it, then writes
  `release=true|false`, `version=` and `previous=` to $GITHUB_OUTPUT (or stdout).

Rules: feat, fix, perf and breaking changes release; docs, chore, ci, test, style,
refactor, build and revert don't. fix and perf bump PATCH, feat bumps MINOR, a breaking
change (`type!:` or a `BREAKING CHANGE:` footer) bumps MAJOR, or MINOR while MAJOR is 0.
The first release counts from 0.0.0. 1.0.0 is declared by hand, by tagging it.
"""

import os
import re
import subprocess
import sys

HEADER = re.compile(r"^(?P<type>[a-z]+)(\([^()\s]+\))?(?P<breaking>!)?: \S")
TAG = re.compile(r"^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$")
BREAKING_FOOTER = re.compile(r"^BREAKING[ -]CHANGE: ", re.MULTILINE)
PATCH_TYPES = ("fix", "perf")
MINOR_TYPES = ("feat",)
NONE, PATCH, MINOR, MAJOR = range(4)


def from_tag(tag):
    """`v1.2.3` -> `1.2.3`; None for anything else."""
    return ".".join(TAG.match(tag).groups()) if TAG.match(tag) else None


def bump_for(message):
    """How much one commit message asks to bump."""
    match = HEADER.match(message)
    if not match:
        return NONE
    if match["breaking"] or BREAKING_FOOTER.search(message):
        return MAJOR
    if match["type"] in MINOR_TYPES:
        return MINOR
    if match["type"] in PATCH_TYPES:
        return PATCH
    return NONE


def next_version(current, messages):
    """The version after `current` (None before the first release) for `messages`, or
    None when none of them releases."""
    bump = max((bump_for(message) for message in messages), default=NONE)
    if bump == NONE:
        return None
    major, minor, patch = (int(part) for part in (current or "0.0.0").split("."))
    if bump == MAJOR and major == 0:
        bump = MINOR
    if bump == MAJOR:
        return f"{major + 1}.0.0"
    if bump == MINOR:
        return f"{major}.{minor + 1}.0"
    return f"{major}.{minor}.{patch + 1}"


def git(*args, repo=None):
    command = ["git", *(["-C", str(repo)] if repo else []), *args]
    return subprocess.run(command, capture_output=True, text=True, check=True).stdout


def latest_tag(repo=None):
    """The highest version tag reachable from HEAD, or None."""
    listed = git("tag", "--merged", "HEAD", "--list", "v*", repo=repo).split()
    tags = [t for t in listed if from_tag(t)]
    return max(tags, key=lambda t: tuple(int(p) for p in from_tag(t).split(".")), default=None)


def messages_since(tag, repo=None):
    """Each commit message on HEAD since `tag`. git puts a newline before every message
    after the first, so each is stripped or its header wouldn't start the string."""
    span = f"{tag}..HEAD" if tag else "HEAD"
    listed = git("log", "--format=%B%x00", span, repo=repo).split("\x00")
    return [message.strip() for message in listed if message.strip()]


def main(argv):
    if argv[1:] != ["plan"]:
        print(__doc__, file=sys.stderr)
        return 2
    previous = latest_tag()
    upcoming = next_version(from_tag(previous) if previous else None, messages_since(previous))
    lines = [
        f"release={'true' if upcoming else 'false'}",
        f"version={upcoming or ''}",
        f"previous={previous or ''}",
    ]
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
