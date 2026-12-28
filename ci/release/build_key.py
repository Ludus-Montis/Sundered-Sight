#!/usr/bin/env python3
"""The key of a playable binary: it changes exactly when the binary's build inputs do.

Usage: build_key.py <platform> [<commit>]   prints e.g. sundered-sight-linux-x86_64-0123456789abcdef

The release workflow caches each built binary under its key and reuses it when the key
matches, so a merge or PR that leaves the game untouched (docs, tooling, a crate the game
doesn't use) re-packages the existing binary instead of rebuilding it (Decision 0004).

The key hashes, at the commit: the git ids of the game's folder, every crate it reaches by
a `path` dependency (read from the manifests at that commit), and the build files every
crate shares; plus BUILD_COMMAND and the platform. The release workflow must build with
BUILD_COMMAND exactly (a test checks), so a changed flag can't reuse a stale binary.
"""

import hashlib
import os
import posixpath
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
GAME = "apps/sundered-sight"
SHARED = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo")
BUILD_COMMAND = "cargo build -p sundered-sight --release --locked"
# Bump to invalidate every cached binary at once (e.g. after changing what is cached).
FORMAT = "1"


def git(root, *args):
    out = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True,
                         check=False)
    return out.stdout.strip() if out.returncode == 0 else None


def path_dependencies(root, commit, folder, seen):
    """Add `folder` and every folder it reaches by `path` dependencies to `seen`."""
    if folder in seen:
        return
    seen.add(folder)
    manifest = git(root, "show", f"{commit}:{folder}/Cargo.toml")
    if manifest is None:
        return
    config = tomllib.loads(manifest)
    for table in ("dependencies", "dev-dependencies", "build-dependencies"):
        for dependency in config.get(table, {}).values():
            if isinstance(dependency, dict) and "path" in dependency:
                target = posixpath.normpath(posixpath.join(folder, dependency["path"]))
                path_dependencies(root, commit, target, seen)


def inputs(root=ROOT, commit="HEAD"):
    """The build inputs of the game at `commit` that exist there, sorted."""
    folders = set()
    path_dependencies(root, commit, GAME, folders)
    candidates = sorted(folders | set(SHARED))
    return [path for path in candidates if git(root, "rev-parse", f"{commit}:{path}")]


def key(root=ROOT, commit="HEAD", platform="linux-x86_64"):
    lines = [f"format {FORMAT}", f"command {BUILD_COMMAND}", f"platform {platform}"]
    lines += [f"{path} {git(root, 'rev-parse', f'{commit}:{path}')}"
              for path in inputs(root, commit)]
    digest = hashlib.sha256("\n".join(lines).encode()).hexdigest()[:16]
    return f"sundered-sight-{platform}-{digest}"


def main(argv):
    if len(argv) not in (2, 3):
        print(__doc__, file=sys.stderr)
        return 2
    result = key(ROOT, argv[2] if len(argv) == 3 else "HEAD", argv[1])
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.write(f"key={result}\n")
    print(result)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
