#!/usr/bin/env python3
"""Which CI areas a change needs, so Bevy is only built when something it uses changed.

Usage:
  changed_areas.py <base-sha> <head-sha>   areas the PR's changes need
  changed_areas.py --all                   every area (pushes to main keep caches warm)
Writes `<area>=true|false` lines to $GITHUB_OUTPUT (or stdout outside Actions).

An area is one root workspace member. A change needs an area when it touches the area's
folder, the folder of a crate it depends on by `path` (found from its Cargo.toml, so a
new dependency is picked up without editing this file), or a build input shared by the
whole workspace, or data a crate it reaches reads (`DATA`: `game`'s content, Decision
0109-1). Docs, specs, Python tooling and the separate Fyrox workspace need none.
"""

import os
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# One entry per root workspace member (ci/test_changed_areas.py checks they match).
AREAS = {
    "sim": "crates/game-sim",
    "quantities": "crates/quantities",
    "sense-kind": "crates/sense-kind",
    "form": "crates/form",
    "anatomy": "crates/anatomy",
    "body-file": "crates/body-file",
    "cases": "crates/mesh-cases",
    "surface": "crates/surface",
    "observation": "crates/observation",
    "senses": "crates/senses",
    "view": "crates/view",
    "perception": "crates/perception",
    "api": "crates/api",
    "host": "crates/host",
    "game": "apps/game",
    "client": "frontends/bevy-client",
    "app": "apps/sundered-sight",
}

# Data folders a crate reads, so a change to them needs every area that reaches the crate.
DATA = {
    "apps/game": ("content/",),
}

# Inputs every build reads. A folder ends with "/".
SHARED = (
    "Cargo.toml",
    "Cargo.lock",
    "clippy.toml",
    "rust-toolchain.toml",
    ".cargo/",
    ".github/workflows/ci.yml",
)


def within(path, folder):
    return path == folder or path.startswith(folder.rstrip("/") + "/")


def path_dependencies(root, folder, seen=None):
    """`folder` and every folder it reaches through `path` dependencies, relative to root."""
    seen = set() if seen is None else seen
    if folder in seen:
        return seen
    seen.add(folder)
    manifest = root / folder / "Cargo.toml"
    if not manifest.is_file():
        return seen
    config = tomllib.loads(manifest.read_text())
    tables = [config.get(name, {}) for name in ("dependencies", "dev-dependencies",
                                                 "build-dependencies")]
    for table in tables:
        for spec in table.values():
            if isinstance(spec, dict) and "path" in spec:
                target = (root / folder / spec["path"]).resolve().relative_to(root.resolve())
                path_dependencies(root, target.as_posix(), seen)
    return seen


def areas_for(paths, root=ROOT):
    """The set of area names the changed `paths` (relative to root) need."""
    root = Path(root)
    needed = set()
    for name, folder in AREAS.items():
        crates = path_dependencies(root, folder)
        inputs = crates | {data for crate in crates for data in DATA.get(crate, ())}
        for path in paths:
            if any(within(path, shared) for shared in SHARED) or any(
                within(path, source) for source in inputs
            ):
                needed.add(name)
                break
    return needed


def changed_paths(base, head):
    out = subprocess.run(
        ["git", "diff", "--name-only", f"{base}...{head}"],
        cwd=ROOT, capture_output=True, text=True, check=True,
    )
    return out.stdout.split()


def main(argv):
    if argv[1:] == ["--all"]:
        needed = set(AREAS)
    elif len(argv) == 3:
        needed = areas_for(changed_paths(argv[1], argv[2]))
    else:
        print(__doc__, file=sys.stderr)
        return 2
    lines = [f"{name}={'true' if name in needed else 'false'}" for name in AREAS]
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
