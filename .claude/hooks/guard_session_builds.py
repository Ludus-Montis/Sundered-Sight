#!/usr/bin/env python3
"""PreToolUse hook on Bash: in a cloud session, compile only the headless crates.

Building Bevy (or Fyrox) from a cold cache takes many minutes in a cloud container, and CI
or the owner's machine does it anyway. So when CLAUDE_CODE_REMOTE is "true", a cargo
command that compiles must name only headless crates (`-p game-sim`, …) and must not widen with `--workspace`,
`--all` or `--manifest-path`. Commands that don't compile (fmt, metadata, --version) and
every command off the cloud are allowed. Exit 2 blocks the call and shows stderr to Claude.

Known limit: a script or alias that runs cargo is not seen; CI is the backstop.
"""

import json
import os
import re
import shlex
import sys

SESSION_CRATES = {
    "api", "game-sim", "observation", "perception", "play", "quantities", "senses", "view",
}  # the headless crates (Decision 0080)
COMPILING = {"build", "b", "check", "c", "clippy", "test", "t", "run", "r", "bench",
             "doc", "d", "nextest", "rustc", "llvm-cov", "mutants", "install"}
WIDENING = {"--workspace", "--all", "--manifest-path"}
SEPARATORS = re.compile(r"&&|\|\||[;|&\n()`]|\$\(")

GUIDE = (
    "Cloud sessions compile only the headless crates; Bevy, Fyrox and whole-workspace\n"
    "builds run in CI or on the owner's machine (CLAUDE.md). Scope it, e.g.\n"
    "  cargo test -p game-sim <test_name>\n"
    "  cargo clippy -p game-sim --all-targets -- -D warnings"
)


def packages(args):
    named = []
    for index, arg in enumerate(args):
        if arg in ("-p", "--package") and index + 1 < len(args):
            named.append(args[index + 1])
        elif arg.startswith(("-p=", "--package=")):
            named.append(arg.split("=", 1)[1])
    return named


def blocked_reason(segment):
    try:
        words = shlex.split(segment)
    except ValueError:
        words = segment.split()
    if not words or words[0] != "cargo":
        return None
    args = [w for w in words[1:] if not w.startswith("+")]
    if "--" in args:
        args = args[: args.index("--")]
    if not args or args[0] not in COMPILING:
        return None
    if any(a.split("=", 1)[0] in WIDENING for a in args):
        return f"`{segment.strip()}` widens past the simulation crate"
    named = packages(args)
    if not named or not set(named) <= SESSION_CRATES:
        return f"`{segment.strip()}` is not scoped to {', '.join(sorted(SESSION_CRATES))}"
    return None


def main():
    if os.environ.get("CLAUDE_CODE_REMOTE") != "true":
        return 0
    try:
        command = json.load(sys.stdin)["tool_input"]["command"]
    except (ValueError, KeyError, TypeError):
        return 0
    reasons = [r for s in SEPARATORS.split(command) if (r := blocked_reason(s))]
    if reasons:
        print("\n".join(reasons) + "\n\n" + GUIDE, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
