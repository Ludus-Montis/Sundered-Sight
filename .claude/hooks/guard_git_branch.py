#!/usr/bin/env python3
"""PreToolUse hook on Bash: no commits or pushes to main, and only Conventional Branches pushed.

Adapted from Abhelm.

CLAUDE.md: every change goes on a branch and through a PR that the owner merges. This hook
blocks, in any command of the line:
- `git commit` while the checked-out branch is `main`
- `git push` naming `main` as a destination (`main`, `HEAD:main`, `x:refs/heads/main`)
- `git push` while on `main` with no refspec
- `git push` of the current branch when its name is not a Conventional Branch
  (feature/, fix/, bugfix/, hotfix/, release/ or chore/, then lowercase kebab-case)
Exit 2 blocks the call and shows stderr to Claude; exit 0 allows it.

The command is read as a shell would read it (shell_reader.py), so a git command in a
heredoc body or a quoted argument (a note, a test, a commit message) is text, not a call.
One inside `$(…)`, after `if`/`then`/`do`, in `bash -c '…'` or in a heredoc handed to a
shell is still checked. A branch in a variable is read through a plain `B=…` assigned
earlier in the call; one that can't be read before the call runs is checked as written
(`$BRANCH`), which is not a Conventional Branch, so the push is blocked.

Known limit: aliases and script files that run git are not seen; the ruleset on main is
the other layer.
"""

import importlib.util
import json
import re
import subprocess
import sys
from pathlib import Path

BRANCH = re.compile(r"^(feature|fix|bugfix|hotfix|release|chore)/[a-z0-9]+(-[a-z0-9]+)*$")
GUIDE = (
    "Every change goes on a Conventional Branch and through a PR the owner merges (CLAUDE.md).\n"
    "A cloud session's assigned claude/... branch is not one. Create one from main:\n"
    "  git checkout -b <feature|fix|chore>/<kebab-case-description>"
)


spec = importlib.util.spec_from_file_location(
    "shell_reader", Path(__file__).resolve().with_name("shell_reader.py")
)
shell_reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shell_reader)


def current_branch(cwd=None):
    try:
        out = subprocess.run(
            ["git", "rev-parse", "--abbrev-ref", "HEAD"], capture_output=True, text=True,
            check=False, cwd=cwd,
        )
        return out.stdout.strip() or None
    except OSError:
        return None


def git_args(words):
    """The words after `git` (skipping -C <dir> and -c k=v), or None if not a git command."""
    while words and re.match(r"^\w+=", words[0]):
        words = words[1:]
    if not words or not words[0].endswith("git"):
        return None, None
    args, cwd, i = words[1:], None, 0
    while i < len(args) and args[i].startswith("-"):
        if args[i] in ("-C", "-c"):
            if args[i] == "-C" and i + 1 < len(args):
                cwd = args[i + 1]
            i += 2
        else:
            i += 1
    return args[i:], cwd


def problem(words, branch_of=current_branch):
    args, cwd = git_args(words)
    if not args:
        return None
    sub, rest = args[0], args[1:]
    if sub == "commit":
        return "committing on main" if branch_of(cwd) == "main" else None
    if sub != "push":
        return None
    positional = [a for a in rest if not a.startswith("-")]
    refspecs = positional[1:]
    for spec in refspecs:
        dest = spec.split(":")[-1].lstrip("+")
        if dest in ("main", "refs/heads/main"):
            return "pushing to main"
    branch = branch_of(cwd)
    if not refspecs:
        if branch == "main":
            return "pushing main"
        if branch and branch != "HEAD" and not BRANCH.match(branch):
            return f"pushing '{branch}', which is not a Conventional Branch"
    for spec in refspecs:
        dest = spec.split(":")[-1].lstrip("+").removeprefix("refs/heads/")
        if dest == "HEAD":
            dest = branch or "HEAD"
        if dest == "main":
            return "pushing main"
        if not BRANCH.match(dest):
            return f"pushing to '{dest}', which is not a Conventional Branch"
    return None


def command_problem(command, branch_of=current_branch):
    """The first rule a git command in `command` would break, or None. A word that can't
    be read before the call runs is checked as written."""
    for words, values in shell_reader.simple_commands(shell_reader.parse(command)):
        texts = [w.raw if v is None else v for w, v in zip(words, values)]
        if reason := problem(texts, branch_of):
            return reason
    return None


def main() -> int:
    try:
        event = json.load(sys.stdin)
        command = event["tool_input"]["command"]
    except (ValueError, KeyError, TypeError) as exc:
        print(f"guard_git_branch: could not read the event ({exc!r})", file=sys.stderr)
        return 2
    if reason := command_problem(command):
        print(f"Blocked: {reason}.\n{GUIDE}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
