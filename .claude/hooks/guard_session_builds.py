#!/usr/bin/env python3
"""PreToolUse hook on Bash: in a cloud session, compile only the headless crates.

Building Bevy (or Fyrox) from a cold cache takes many minutes in a cloud container, and CI
or the owner's machine does it anyway. So when CLAUDE_CODE_REMOTE is "true", a cargo
command that compiles must name only headless crates (`-p game-sim`, …) and must not widen with `--workspace`,
`--all` or `--manifest-path`. Commands that don't compile (fmt, metadata, --version) and
every command off the cloud are allowed. Exit 2 blocks the call and shows stderr to Claude.

The command is read as a shell would read it (shell_reader.py), so only real cargo calls
count: a crate named in a heredoc body or in a quoted argument to another command (`echo`,
`git commit -m`, a script written to a file) is text, not a call. A call inside `$(…)`, in
a `bash -c '…'` or a heredoc handed to a shell is still checked. `-p "$c"` is read through
a plain `c=…` assigned earlier in the call; a crate that can't be read before the call runs
(a loop variable, a substitution) is blocked, as it may be a frontend.

Known limit: a script file or alias that runs cargo is not seen; CI is the backstop.
"""

import importlib.util
import json
import os
import sys
from pathlib import Path

SESSION_CRATES = {
    "api", "game-sim", "observation", "perception", "host", "quantities", "senses", "view",
}  # the headless crates (Decision 0080)
COMPILING = {"build", "b", "check", "c", "clippy", "test", "t", "run", "r", "bench",
             "doc", "d", "nextest", "rustc", "llvm-cov", "mutants", "install"}
WIDENING = {"--workspace", "--all", "--manifest-path"}

GUIDE = (
    "Cloud sessions compile only the headless crates; Bevy, Fyrox and whole-workspace\n"
    "builds run in CI or on the owner's machine (CLAUDE.md). Scope it, e.g.\n"
    "  cargo test -p game-sim <test_name>\n"
    "  cargo clippy -p game-sim --all-targets -- -D warnings"
)

spec = importlib.util.spec_from_file_location(
    "shell_reader", Path(__file__).resolve().with_name("shell_reader.py")
)
shell_reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shell_reader)


def packages(args):
    named = []
    for index, arg in enumerate(args):
        if arg in ("-p", "--package") and index + 1 < len(args):
            named.append(args[index + 1])
        elif arg is not None and arg.startswith(("-p=", "--package=")):
            named.append(arg.split("=", 1)[1])
    return named


def blocked_reason(shown, args):
    """Why `cargo <args>` may not run here, or None. An arg is None where its text can't be
    known before the call runs: an unknown subcommand counts as compiling, and an unknown
    crate as one outside SESSION_CRATES."""
    args = [a for a in args if a is None or not a.startswith("+")]
    if "--" in args:
        args = args[: args.index("--")]
    if not args or (args[0] is not None and args[0] not in COMPILING):
        return None
    if any(a is not None and a.split("=", 1)[0] in WIDENING for a in args):
        return f"`{shown}` widens past the simulation crate"
    named = packages(args)
    if None in named:
        return f"`{shown}` names a crate this hook can't read before it runs; name it literally"
    if not named or not set(named) <= SESSION_CRATES:
        return f"`{shown}` is not scoped to {', '.join(sorted(SESSION_CRATES))}"
    return None


def reasons(command):
    """Why any cargo call that `command` would run may not run here."""
    found = []
    for words, values in shell_reader.simple_commands(shell_reader.parse(command)):
        if values[0] == "cargo":
            shown = " ".join(w.raw for w in words)
            found += filter(None, [blocked_reason(shown, values[1:])])
    return found


def main():
    if os.environ.get("CLAUDE_CODE_REMOTE") != "true":
        return 0
    try:
        command = json.load(sys.stdin)["tool_input"]["command"]
    except (ValueError, KeyError, TypeError):
        return 0
    found = reasons(command)
    if found:
        print("\n".join(found) + "\n\n" + GUIDE, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
