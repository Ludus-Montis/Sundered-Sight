#!/usr/bin/env python3
"""PreToolUse hook on Bash: an agent doesn't push a commit message that CI would reject.

Agent sessions don't run pre-commit's commit-msg hook, so before any `git push` this checks
every commit not yet on a remote. It uses `committed` (with committed.toml) where it is
installed, and the shared rules in ci/commit_rules.py otherwise. Exit 2 blocks the push
and shows stderr to Claude, who rewords the unpushed commits; pushed history is never
rewritten (CLAUDE.md).

Known limit: a script or alias that runs git is not seen; pr-lint.yml is the backstop.
"""

import importlib.util
import json
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

HOOKS = Path(__file__).resolve().parent
ROOT = HOOKS.parent.parent


def sibling(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


branch_guard = sibling("guard_git_branch", HOOKS / "guard_git_branch.py")
commit_rules = sibling("commit_rules", ROOT / "ci" / "commit_rules.py")

GUIDE = (
    "Reword the unpushed commits before pushing (their messages become the changelog):\n"
    "  the last one: git commit --amend; earlier ones: git reset --soft <base> and recommit.\n"
    "Allowed types and the subject limit are in committed.toml."
)


def is_push(segment):
    try:
        words = shlex.split(segment)
    except ValueError:
        words = segment.split()
    args, _ = branch_guard.git_args(words)
    return bool(args) and args[0] == "push"


def git(*args, repo=ROOT):
    out = subprocess.run(["git", *args], cwd=repo, capture_output=True, text=True, check=False)
    return out.stdout if out.returncode == 0 else ""


def unpushed_commits(repo=ROOT):
    """(sha, message) for each non-merge commit on HEAD that no remote has, oldest first.
    Merges are skipped as in pr-lint.yml: stacked branches are updated by merging."""
    shas = git("rev-list", "--reverse", "--no-merges", "HEAD", "--not", "--remotes", repo=repo).split()
    return [(sha, git("log", "-1", "--format=%B", sha, repo=repo)) for sha in shas]


def installed_committed():
    """A checker that runs `committed` on a message, or None if it isn't installed."""
    binary = shutil.which("committed")
    if binary is None:
        return None

    def check(message):
        out = subprocess.run(
            [binary, "--config", str(ROOT / "committed.toml"), "--commit-file", "-"],
            input=message, capture_output=True, text=True, check=False,
        )
        return None if out.returncode == 0 else (out.stdout + out.stderr).strip()

    return check


def problems_for(command, unpushed=unpushed_commits, committed=None):
    segments = branch_guard.SEPARATORS.split(branch_guard.REDIRECT.sub(" ", command))
    if not any(is_push(segment) for segment in segments):
        return []
    rules = None if committed else commit_rules.load(ROOT)
    found = []
    for sha, message in unpushed():
        if committed:
            problem = committed(message)
        else:
            subject = message.splitlines()[0] if message else ""
            problem = "; ".join(commit_rules.subject_problems(subject, rules))
        if problem:
            found.append(f"{sha[:7]}: {problem}")
    return found


def main():
    try:
        command = json.load(sys.stdin)["tool_input"]["command"]
    except (ValueError, KeyError, TypeError):
        return 0
    found = problems_for(command, committed=installed_committed())
    if found:
        print("Blocked: commit messages CI would reject.\n" + "\n".join(found) + "\n\n" + GUIDE,
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
