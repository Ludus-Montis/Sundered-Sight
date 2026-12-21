#!/usr/bin/env python3
"""PreToolUse hook on Bash: an agent doesn't commit or push a message that CI would reject.

Agent sessions don't run pre-commit's commit-msg hook, so this checks the message of a
`git commit` given with -m/--message, -F/--file or a heredoc, and before any `git push`
every commit not yet on a remote. It uses `committed` (with committed.toml) where it is
installed, and the shared rules in ci/commit_rules.py otherwise. Exit 2 blocks the call
and shows stderr to Claude, who rewords the message; pushed history is never rewritten
(CLAUDE.md).

Known limits: a script or alias that runs git is not seen, nor a message written in an
editor or read from stdin; pr-lint.yml is the backstop.
"""

import importlib.util
import json
import re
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
    "Reword the message before committing, and the unpushed commits before pushing (their\n"
    "messages become the changelog): the last one: git commit --amend; earlier ones:\n"
    "git reset --soft <base> and recommit. Types and the subject limit are in committed.toml."
)
# The body of a heredoc opened on a git commit's own line, as agents write messages:
# -m "$(cat <<'EOF' ... EOF)" or -F - <<'EOF'. git must start a command (a line, or after
# ; & |), and the heredoc must open before the next command, so quoted mentions don't count.
COMMIT_HEREDOC = re.compile(
    r"(?:^|[;&|])[ \t]*git\b[^\n`;&|]*?\bcommit\b[^\n`;&|]*?<<-?\s*(['\"]?)(?P<tag>\w+)\1[^\n]*\n"
    r"(?P<body>.*?)\n\s*(?P=tag)\b",
    re.S | re.M,
)
MESSAGE_FLAGS = {"-m": "message", "--message": "message", "-F": "file", "--file": "file"}


def words_of(segment):
    try:
        return shlex.split(segment)
    except ValueError:
        return segment.split()


def subcommand_args(segment, name):
    """The arguments after `git <name>` in `segment`, or None if it runs something else."""
    args, _ = branch_guard.git_args(words_of(segment))
    return args[1:] if args and args[0] == name else None


def message_options(args):
    """(kind, value) for each -m/--message/-F/--file in a commit's arguments, in order.
    A short-option cluster ending in the flag (-am) takes the next word as its value."""
    found, i = [], 0
    while i < len(args):
        arg = args[i]
        flag, _, value = arg.partition("=") if arg.startswith("--") else (arg, "", "")
        if not arg.startswith("--") and re.fullmatch(r"-[a-zA-Z]*[mF]", arg):
            flag = "-" + arg[-1]
        elif not arg.startswith("--") and arg[:2] in MESSAGE_FLAGS and len(arg) > 2:
            flag, value = arg[:2], arg[2:]
        if flag in MESSAGE_FLAGS:
            if not value and "=" not in arg:
                i, value = i + 1, args[i + 1] if i + 1 < len(args) else ""
            found.append((MESSAGE_FLAGS[flag], value))
        i += 1
    return found


def commit_message(command, segments):
    """The message a `git commit` in `command` gives, or None if it gives none we can read
    (an editor, stdin, or a substitution other than a heredoc)."""
    commits = [a for a in (subcommand_args(s, "commit") for s in segments) if a is not None]
    if not commits:
        return None
    heredoc = COMMIT_HEREDOC.search(command)
    if heredoc:
        return heredoc["body"]
    options = message_options(commits[0])
    if not options or any(value.strip("\"'") in ("", "-") for _, value in options):
        return None
    files = [value for kind, value in options if kind == "file"]
    if files:
        path = Path(files[0])
        return path.read_text() if path.is_file() else None
    return "\n\n".join(value for _, value in options)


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


def fallback_check(message):
    """The shared rules' verdict on a message's subject, for sessions without `committed`."""
    subject = message.splitlines()[0] if message else ""
    return "; ".join(commit_rules.subject_problems(subject, commit_rules.load(ROOT))) or None


def problems_for(command, unpushed=unpushed_commits, committed=None):
    segments = branch_guard.SEPARATORS.split(branch_guard.REDIRECT.sub(" ", command))
    check = committed or fallback_check
    found = []
    message = commit_message(command, segments)
    if message is not None and (problem := check(message)):
        found.append(f"commit message: {problem}")
    if any(subcommand_args(segment, "push") is not None for segment in segments):
        for sha, pushed_message in unpushed():
            if problem := check(pushed_message):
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
