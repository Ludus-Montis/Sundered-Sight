#!/usr/bin/env python3
"""PreToolUse hook on Bash: an agent doesn't commit or push a message that CI would reject.

Agent sessions don't run pre-commit's commit-msg hook, so this checks the message of a
`git commit` given with -m/--message, -F/--file or a heredoc, and before any `git push`
every commit not yet on a remote. It uses `committed` (with committed.toml) where it is
installed, and the shared rules in ci/commit_rules.py otherwise. Exit 2 blocks the call
and shows stderr to Claude, who rewords the message; pushed history is never rewritten
(CLAUDE.md).

The hook reads the command before it runs (shell_reader.py), so it checks the message
the commit will get, not what is on disk now:
- a -F file that the same call writes first (`>`, `>>` or `tee`, from a heredoc or a
  literal `echo`) is checked by the text written;
- `-m "$T"` is checked as the value of a plain `T=…` assigned earlier in the call;
- so a commit and a push in one call are covered too: the push check sees only commits
  that exist, and the new one is checked by its message.
A message it can't read before the call runs (a variable it can't resolve, a
substitution other than `cat` of a heredoc, a file this call writes some other way) is
blocked with a request to give literal text or a file written in an earlier call, so no
message passes unchecked.

Known limits: a script or alias that runs git is not seen, nor a message written in an
editor; `cd` in the call is not followed, so a relative -F path is read from the directory
the call starts in; pr-lint.yml is the backstop.
"""

import importlib.util
import itertools
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import guard_git_branch as branch_guard  # beside this hook
import shell_reader

HOOKS = Path(__file__).resolve().parent
ROOT = HOOKS.parent.parent


def sibling(name, path):
    """A module outside this folder, such as ci/commit_rules.py."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


commit_rules = sibling("commit_rules", ROOT / "ci" / "commit_rules.py")

GUIDE = (
    "Reword the message before committing, and the unpushed commits before pushing (their\n"
    "messages become the changelog): the last one: git commit --amend; earlier ones:\n"
    "git reset --soft <base> and recommit. Types and the subject limit are in committed.toml."
)
UNEXPANDED = (
    "it holds `$…` this hook can't expand before the call runs; use -m with literal text "
    "or -F with a file written in an earlier call"
)
SAME_CALL = (
    "`{}` is written by this same call in a way this hook can't read before it runs; "
    "write the file in one call and commit in the next"
)
STDIN = (
    "its message on stdin can't be read before the call runs; use -F with a file written "
    "in an earlier call"
)
UNKNOWN = "\x00"  # stands in for a word whose text can't be known before the call runs
MESSAGE_FLAGS = {"-m": "message", "--message": "message", "-F": "file", "--file": "file"}
STDOUT_REDIRECTS = {">", ">|", ">>", "&>", "&>>"}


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


class Call:
    """What one Bash call does that matters to commit messages, read in order before it
    runs: variables it assigns, files it writes, the commits it makes and whether it pushes."""

    def __init__(self, read_file):
        self.env, self.written, self.read_file = {}, {}, read_file
        self.commits, self.pushes = [], False

    def run(self, commands):
        piped = None
        for command in commands:
            if pairs := shell_reader.assignments_only(command):
                self.env.update({name: self.text_of(word) for name, word in pairs})
                piped = None
                continue
            words = self.words_of(command)
            stdin = self.stdin_of(command, piped)
            piped = output_of(words, stdin)
            self.record_writes(command, words, stdin, piped)
            args, _ = branch_guard.git_args(words)
            if args and args[0] == "commit":
                self.commits.append(self.message_of(args[1:], stdin))
            self.pushes |= bool(args) and args[0] == "push"
        return self

    def text_of(self, word):
        return word.value(self.env, run=self.substitution_output)

    def substitution_output(self, commands):
        """What `$(…)` prints, when it is one command whose output is known (`cat <<EOF`)."""
        if len(commands) != 1:
            return None
        return output_of(self.words_of(commands[0]), self.stdin_of(commands[0], None))

    def words_of(self, command):
        """The command's words as text, without leading `NAME=value` prefixes; UNKNOWN for
        any word that can't be read before the call runs."""
        words = list(command.words)
        while words and words[0].assignment():
            words.pop(0)
        return [UNKNOWN if (text := self.text_of(w)) is None else text for w in words]

    def stdin_of(self, command, piped):
        for redirect in command.redirects:
            if redirect.heredoc:
                return redirect.heredoc.text()
            if redirect.op == "<<<":
                text = self.text_of(redirect.target)
                return None if text is None else text + "\n"
            if redirect.op == "<":
                return None
        return piped if command.piped else None

    def record_writes(self, command, words, stdin, stdout):
        for redirect in command.redirects:
            if redirect.op in STDOUT_REDIRECTS and redirect.fd in ("", "1"):
                self.write(self.text_of(redirect.target), stdout, ">>" in redirect.op)
        if words[:1] == ["tee"]:
            append = any(w in ("-a", "--append") for w in words[1:])
            for path in (w for w in words[1:] if not w.startswith("-")):
                self.write(path, stdin, append)

    def write(self, path, text, append):
        """Note that `path` will hold `text` (None: unknown), or have it appended."""
        if path is None or UNKNOWN in path:
            return
        key = os.path.normpath(path)
        if append:
            before = self.written[key] if key in self.written else (self.read_file(path) or "")
            text = None if before is None or text is None else before + text
        self.written[key] = text

    def message_of(self, args, stdin):
        """("text", message) for a commit, ("problem", why) if its message can't be read
        before the call runs, or None if it gives none (an editor, --no-edit)."""
        options = message_options(args)
        if not options or any(value == "" for _, value in options):
            return None
        if any(UNKNOWN in value for _, value in options):
            return "problem", UNEXPANDED
        files = [value for kind, value in options if kind == "file"]
        if not files:
            return "text", "\n\n".join(value for _, value in options)
        if files[0] == "-":
            return ("text", stdin) if stdin is not None else ("problem", STDIN)
        key = os.path.normpath(files[0])
        if key in self.written:
            text = self.written[key]
            return ("text", text) if text is not None else ("problem", SAME_CALL.format(files[0]))
        text = self.read_file(files[0])
        return None if text is None else ("text", text)


def output_of(words, stdin):
    """What a command prints, when this hook can tell before it runs: `cat` or `tee` of a
    known stdin, or `echo` of known words; None otherwise."""
    name, args = (words[0], words[1:]) if words else (None, [])
    if name == "tee" or (name == "cat" and all(a.startswith("-") for a in args)):
        return stdin
    if name != "echo" or any(UNKNOWN in a for a in args):
        return None
    flags = list(itertools.takewhile(lambda a: re.fullmatch(r"-[neE]+", a), args))
    text = " ".join(args[len(flags):])
    if any("e" in f for f in flags) and "\\" in text:
        return None
    return text + ("" if any("n" in f for f in flags) else "\n")


def read_file(path):
    path = Path(path)
    try:
        return path.read_text() if path.is_file() else None
    except (OSError, UnicodeDecodeError):
        return None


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
    check = committed or fallback_check
    call = Call(read_file).run(shell_reader.parse(command))
    found = []
    for verdict in filter(None, call.commits):
        kind, detail = verdict
        if problem := (check(detail) if kind == "text" else detail):
            found.append(f"commit message: {problem}")
    if call.pushes:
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
        print("Blocked: commit messages CI would reject, or this hook can't read.\n" + "\n".join(found) + "\n\n" + GUIDE,
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
