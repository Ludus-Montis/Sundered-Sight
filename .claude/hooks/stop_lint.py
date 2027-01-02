#!/usr/bin/env python3
"""Stop hook: an agent doesn't finish with red formatting or lint.

Adapted from Abhelm.

When the agent is about to stop, find the crates with changed `.rs` files (uncommitted,
untracked, or committed on this branch since it left origin/main), then run
`cargo fmt --check` and `cargo clippy --lib --bins -- -D warnings` on those crates.
Test targets are left out: in a TDD red phase they deliberately don't compile yet.
pre-commit and CI lint them.
If either fails, exit 2 with the failing lines, which sends the agent back to fix them.

It blocks at most once in a row: when the stop was already continued by a stop hook
(`stop_hook_active`), it lets the agent stop, so a fix that is not possible can't loop.
It does nothing when there is no Cargo workspace yet or no `.rs` file changed. Files in the
separate Fyrox workspace are skipped: their crates are not root workspace members.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

TAIL = 30
TIMEOUT = 600
# Separate Cargo workspaces that root-level `cargo -p` cannot reach.
OTHER_WORKSPACES = ("engines/fyrox-spike/",)
# In a cloud session only these crates are compiled (guard_session_builds.py); CI covers
# the rest.
SESSION_CRATES = {
    "api", "form", "game", "game-sim", "mesh-cases", "observation", "perception", "host", "quantities",
    "sense-kind", "anatomy", "body-file", "senses", "surface", "view",
}  # the headless crates (Decision 0080)


def git(args, cwd):
    out = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, check=False)
    return out.stdout.splitlines() if out.returncode == 0 else []


def changed_rs_files(root: Path):
    files = set()
    base = git(["merge-base", "HEAD", "origin/main"], root)
    if base:
        files.update(git(["diff", "--name-only", base[0]], root))
    files.update(git(["diff", "--name-only", "HEAD"], root))
    files.update(git(["ls-files", "--others", "--exclude-standard"], root))
    return sorted(
        f
        for f in files
        if f.endswith(".rs") and (root / f).is_file() and not f.startswith(OTHER_WORKSPACES)
    )


def package_name(manifest: Path):
    """The [package] name in a Cargo.toml, or None for a virtual manifest."""
    in_package = False
    for line in manifest.read_text().splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            in_package = stripped == "[package]"
        elif in_package and stripped.startswith("name") and "=" in stripped:
            return stripped.split("=", 1)[1].strip().strip('"')
    return None


def crates_for(files, root: Path):
    crates = set()
    for f in files:
        for parent in (root / f).parents:
            manifest = parent / "Cargo.toml"
            if manifest.is_file():
                name = package_name(manifest)
                if name:
                    crates.add(name)
                break
            if parent == root:
                break
    return sorted(crates)


def run(cmd, cwd):
    try:
        out = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=TIMEOUT, check=False)
    except (OSError, subprocess.TimeoutExpired) as exc:
        return True, f"{' '.join(cmd)}: could not run ({exc})"
    if out.returncode == 0:
        return True, ""
    lines = (out.stdout + out.stderr).strip().splitlines()
    return False, "\n".join(lines[-TAIL:])


def main() -> int:
    try:
        event = json.load(sys.stdin)
    except ValueError:
        event = {}
    if event.get("stop_hook_active"):
        return 0
    top = git(["rev-parse", "--show-toplevel"], None)
    if not top:
        return 0
    root = Path(top[0])
    if not (root / "Cargo.toml").is_file():
        return 0
    crates = crates_for(changed_rs_files(root), root)
    if os.environ.get("CLAUDE_CODE_REMOTE") == "true":
        crates = [name for name in crates if name in SESSION_CRATES]
    if not crates:
        return 0
    packages = [arg for name in crates for arg in ("-p", name)]
    locked = ["--locked"] if (root / "Cargo.lock").is_file() else []
    failures = []
    for cmd in (
        ["cargo", "fmt", "--check", *packages],
        ["cargo", "clippy", *locked, *packages, "--lib", "--bins", "--", "-D", "warnings"],
    ):
        ok, output = run(cmd, root)
        if not ok:
            failures.append(f"$ {' '.join(cmd)}\n{output}")
    if failures:
        print(
            "Fix formatting and lint before stopping:\n\n" + "\n\n".join(failures),
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
