#!/usr/bin/env python3
"""Fails when a headless crate's source file is over the line limit (Decisions 0006, 0080).

Usage: size_check.py [root]   (root defaults to the repository)

Test files are exempt: acceptance tests under `tests/` and unit tests in `*.tests.rs`.
Functions are held to 40 lines by clippy's `too_many_lines` instead.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# The most lines a source file may have.
LINE_LIMIT = 300
# The crates the limit applies to: the headless ones (Decision 0080).
CRATES = (
    "crates/api",
    "crates/game-sim",
    "crates/host",
    "crates/observation",
    "crates/perception",
    "crates/quantities",
    "crates/sense-kind",
    "crates/senses",
    "crates/form",
    "crates/anatomy",
    "crates/body-file",
    "crates/mesh-cases",
    "crates/surface",
    "crates/view",
    "apps/game",
)


def is_test_file(relative):
    return relative.name.endswith(".tests.rs") or "tests" in relative.parts


def long_files(root):
    """Every non-test `.rs` file in the crates over the limit, as (path, lines), in path order."""
    found = []
    for crate in (Path(root) / folder for folder in CRATES):
        for path in sorted(crate.rglob("*.rs")):
            if is_test_file(path.relative_to(crate)):
                continue
            lines = len(path.read_text().splitlines())
            if lines > LINE_LIMIT:
                found.append((path.relative_to(root).as_posix(), lines))
    return sorted(found)


def main(argv):
    root = Path(argv[0]) if argv else ROOT
    found = long_files(root)
    for path, lines in found:
        print(f"{path}: {lines} lines, over the {LINE_LIMIT}-line limit (Decision 0006)")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
