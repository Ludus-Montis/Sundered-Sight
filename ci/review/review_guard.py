#!/usr/bin/env python3
"""PreToolUse hook for the Claude review in CI (Decision 0007): it reads the checkout and
writes nothing.

Usage (from the workflow's settings): review_guard.py <checkout root>

- File-writing tools are blocked: the review comes back as structured output, and the
  workflow writes review.md itself.
- Read, Grep and Glob stay inside the checkout, out of its .git folder.
- Bash runs only plain `git diff`, `git log`, `git show` and `gh pr view`: no chaining,
  redirection or substitution, and no git option that reads or writes other files.
- Any other tool passes; it isn't this guard's call.

Exit 2 blocks the call and shows stderr to Claude.
"""

import json
import re
import sys
from pathlib import Path

WRITING = {"Write", "Edit", "MultiEdit", "NotebookEdit"}
COMMAND = re.compile(r"(git (diff|log|show)|gh pr view)( .*)?")
SHELL = re.compile(r"[;&|`$<>\n\\]|\(")
GIT_ESCAPES = ("--no-index", "--output", "--ext-diff")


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
    if SHELL.search(command) or not COMMAND.fullmatch(command):
        return f"`{command}`: only plain git diff/log/show and gh pr view commands run here"
    if any(escape in command for escape in GIT_ESCAPES):
        return f"`{command}`: git options that read or write other files are not allowed"
    return None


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
