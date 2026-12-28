#!/usr/bin/env python3
"""Each workspace crate depends only on the workspace crates it may (spec 0006, 3a.3).

Usage: crate_boundaries.py [root]   (root defaults to the repository)

The game's premise rests on the client never reaching the truth, and Decision 0020-1
enforces that through dependencies: a crate can't name a crate it doesn't depend on. This
holds the line with an allow-list. Every `path` dependency (normal, dev or build) of every
root workspace member must be on that member's list, and a member missing from the list
fails, so a new crate or dependency is a deliberate, reviewed edit here. Because every
crate's direct dependencies are checked, nothing can reach a crate indirectly either.
Dependencies from outside the workspace (Bevy, serde) aren't checked.
"""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

HEADLESS = {"quantities", "form", "observation", "view", "game-sim", "senses", "perception", "api"}

# The workspace crates each workspace crate may depend on (Decisions 0020-1, 0086-1, 0095-2, 0108-3, 0112-2).
ALLOWED = {
    "quantities": set(),
    "form": {"quantities"},
    # Spec 0006 3a.6: the meshers' benchmark terrain, from what is seen alone. Test and
    # benchmark support: a crate may name it only as a dev-dependency.
    "mesh-cases": {"quantities", "form"},
    "observation": {"quantities", "form"},
    "view": {"quantities", "form"},
    "game-sim": {"quantities"},
    "senses": {"quantities", "observation", "form", "game-sim"},
    "perception": {"quantities", "observation", "view", "form"},
    "api": {"quantities", "view"},
    "host": HEADLESS,
    # Decision 0112-2: the game is headless, and runs any frontend through `api::Frontend`.
    "game": HEADLESS | {"host"},
    # The client never sees the world.
    # `mesh-cases` is a dev-dependency only: the mesher's tests and benchmark (3a.6 M1, M2).
    "bevy-client": {"quantities", "view", "form", "api", "mesh-cases"},
    # The one package that names a frontend. Its walk test (spec 0006, 3a.5 R6) reads what a
    # frontend sees, never the world.
    "sundered-sight": {"game", "api", "bevy-client", "view", "quantities"},
}

TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


def manifest(folder):
    return tomllib.loads((folder / "Cargo.toml").read_text())


def members(root):
    """Each root workspace member's folder, by its package name."""
    found = {}
    for member in manifest(root)["workspace"]["members"]:
        folder = root / member
        found[manifest(folder)["package"]["name"]] = folder
    return found


def path_dependencies(folder, names_by_folder):
    """The workspace crates `folder`'s manifest depends on by `path`, in any table."""
    config = manifest(folder)
    found = set()
    for table in TABLES:
        for spec in config.get(table, {}).values():
            if isinstance(spec, dict) and "path" in spec:
                target = (folder / spec["path"]).resolve()
                found.add(names_by_folder.get(target, target.name))
    return found


def problems(root, allowed):
    """One line per crate missing from `allowed`, or per dependency it doesn't allow."""
    root = Path(root)
    crates = members(root)
    names_by_folder = {folder.resolve(): name for name, folder in crates.items()}
    found = []
    for name, folder in sorted(crates.items()):
        if name not in allowed:
            found.append(f"{name}: not in the allow-list (ci/crate_boundaries.py)")
            continue
        for dependency in sorted(path_dependencies(folder, names_by_folder) - allowed[name]):
            found.append(f"{name} may not depend on {dependency}")
    return found


def main(argv):
    root = Path(argv[0]) if argv else ROOT
    found = problems(root, ALLOWED)
    for line in found:
        print(line)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
