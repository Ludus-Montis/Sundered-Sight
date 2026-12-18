#!/usr/bin/env python3
"""PreToolUse hook for the Claude review in CI (Decision 0007): it reads the checkout and
writes nothing.

Usage (from the workflow's settings): review_guard.py <checkout root>

- File-writing tools are blocked: the review comes back as structured output, and the
  workflow writes review.md itself.
- Read, Grep and Glob stay inside the checkout, out of its .git folder.
- Bash runs only `git diff`, `git log`, `git show` and `gh pr view`, with no chaining,
  redirection or substitution. Each takes only the flags in its row of FLAGS; any other
  argument is a revision or a path inside the checkout.
- Any other tool passes; it isn't this guard's call.

Exit 2 blocks the call and shows stderr to Claude.
"""

import json
import re
import shlex
import sys
from pathlib import Path

WRITING = {"Write", "Edit", "MultiEdit", "NotebookEdit"}
SHELL = re.compile(r"[;&|`$<>\n\\]|\(")

# Per command: flags allowed alone, flags that take a value (`--flag=value`, or the next
# word), and a pattern for flags with a number attached (`-5`, `-U10`, `-n3`).
GIT_OUTPUT = {"--stat", "--name-only", "--name-status", "--numstat", "--shortstat", "-p",
              "--patch", "--no-color", "-w", "--ignore-all-space", "-M", "--find-renames"}
FLAGS = {
    ("git", "diff"): (GIT_OUTPUT | {"--word-diff", "--minimal"},
                      {"-U", "--unified", "--diff-filter"}, r"-U\d+"),
    ("git", "log"): (GIT_OUTPUT | {"--oneline", "--first-parent", "--no-merges", "--reverse",
                                   "--follow", "--graph", "--decorate"},
                     {"-n", "--max-count", "--format", "--pretty", "--since", "--until",
                      "--author", "--grep"}, r"-\d+|-n\d+|-U\d+"),
    ("git", "show"): (GIT_OUTPUT | {"--oneline", "--no-patch", "-s"},
                      {"-U", "--unified", "--format", "--pretty"}, r"-U\d+"),
    ("gh", "pr", "view"): ({"--comments"}, {"--json"}, None),
}


def inside(path, root):
    """Whether `path` (absolute, or relative to root) is in root and not in root/.git."""
    if path.startswith("~"):
        return False
    resolved = (root / path).resolve()
    return resolved.is_relative_to(root) and not resolved.is_relative_to(root / ".git")


def relative_pattern(pattern):
    """Whether a glob pattern stays below its search path."""
    return not pattern.startswith(("/", "~")) and ".." not in Path(pattern).parts


def command_reason(command):
    """Why `command` may not run, or None."""
    try:
        words = shlex.split(command)
    except ValueError:
        words = None
    if SHELL.search(command) or not words:
        return f"`{command}`: only single, plain git diff/log/show and gh pr view commands run"
    for name, flags in FLAGS.items():
        if tuple(words[: len(name)]) == name:
            return argument_reason(words[len(name):], flags)
    return f"`{command}`: only git diff/log/show and gh pr view run here"


def argument_reason(args, flags):
    """Why these arguments may not be passed, or None."""
    alone, valued, attached = flags
    words = iter(args)
    for word in words:
        if word == "--" or not word.startswith("-"):
            if word != "--" and not safe_positional(word):
                return f"`{word}`: revisions and paths must stay inside the checkout"
            continue
        flag = word.split("=", 1)[0]
        if word in alone or (attached and re.fullmatch(attached, word)):
            continue
        if flag in valued:
            # `--flag=value` carries its value; otherwise the next word is it.
            value = word.split("=", 1)[1] if "=" in word else next(words, "")
            if value and not value.startswith("-"):
                continue
        return f"`{word}`: not an allowed flag here"
    return None


def safe_positional(word):
    """A revision or path that can't point outside the checkout."""
    return not word.startswith(("/", "~")) and ".." not in Path(word).parts


def blocked_reason(tool, tool_input, root):
    if tool in WRITING:
        return "The review writes no files: return it as the structured output's `review`."
    if tool == "Read" and not inside(tool_input.get("file_path", ""), root):
        return "Read only files in the checkout, outside .git."
    if tool in ("Grep", "Glob"):
        if not inside(tool_input.get("path", "."), root):
            return "Search only the checkout, outside .git."
        if tool == "Glob" and not relative_pattern(tool_input.get("pattern", "")):
            return "Glob patterns stay below the search path."
        if tool == "Grep" and not relative_pattern(tool_input.get("glob", "")):
            return "Grep globs stay below the search path."
    if tool == "Bash":
        return command_reason(tool_input.get("command", "").strip())
    return None


def main(argv):
    root = Path(argv[0]).resolve()
    event = json.load(sys.stdin)
    reason = blocked_reason(event.get("tool_name", ""), event.get("tool_input", {}), root)
    if reason:
        print(reason, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
