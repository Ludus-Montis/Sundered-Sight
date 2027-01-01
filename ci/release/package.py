#!/usr/bin/env python3
"""Make the playable zip a release attaches: the game binary, its content and a README, in one
folder. The game reads `content/` beside itself when it starts (Decision 0109-1), so the zip
holds this checkout's `content/`, from the same commit as the binary.

Usage: package.py <binary> <version> <platform> <commit> <out-dir>
  e.g. package.py target/release/sundered-sight.exe 0.2.0 windows-x86_64 abc1234 dist
The branch built, for BUILD.txt, is $GITHUB_HEAD_REF on a pull request, else $GITHUB_REF_NAME.
Prints the zip's path, and writes `archive=<path>` to $GITHUB_OUTPUT when set.
The same script runs on the Windows and Linux runners, so both zips have one layout.
"""

import os
import sys
import zipfile
from pathlib import Path

# The game's content, read at start (Decision 0109-1): this checkout's, so the commit's.
CONTENT = Path(__file__).resolve().parent.parent.parent / "content"

README = """Sundered-Sight {version} ({platform})
Built from commit {commit}.

An early prototype: a small hand-made map you can walk around.

Play
  {run}

Controls
  WASD or the arrow keys: move. Hold a key to keep moving.

{notes}
Release notes and other downloads: https://github.com/Ludus-Montis/Sundered-Sight/releases
"""

WINDOWS_NOTES = """Windows may warn about an unrecognised app the first time, because the build is not
signed: choose "More info", then "Run anyway".
"""

LINUX_NOTES = """Needs a desktop session (Wayland or X11) and the ALSA and udev libraries, which most
desktop distributions already have.
"""


def add_file(contents, name, data, mode):
    info = zipfile.ZipInfo(name)
    info.external_attr = mode << 16
    info.compress_type = zipfile.ZIP_DEFLATED
    contents.writestr(info, data)


def package(binary, version, platform, commit, out_dir, content=CONTENT, branch=""):
    """Write `sundered-sight-<version>-<platform>.zip` into `out_dir`, with the files under
    `content` in its `content/` folder and a BUILD.txt naming the version and `branch` for the
    game's development line (spec 0184, 4.1 R13); return its path."""
    binary = Path(binary)
    name = f"sundered-sight-{version}-{platform}"
    out_dir = Path(out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    windows = binary.suffix == ".exe"
    readme = README.format(
        version=version,
        platform=platform,
        commit=commit,
        run=f"Double-click {binary.name}." if windows else f"./{binary.name}",
        notes=WINDOWS_NOTES if windows else LINUX_NOTES,
    )
    archive = out_dir / f"{name}.zip"
    with zipfile.ZipFile(archive, "w", compression=zipfile.ZIP_DEFLATED) as contents:
        add_file(contents, f"{name}/{binary.name}", binary.read_bytes(), 0o100755)
        add_file(contents, f"{name}/README.txt", readme, 0o100644)
        build = f"{version} {branch}".strip() + "\n"
        add_file(contents, f"{name}/BUILD.txt", build, 0o100644)
        for path in sorted(p for p in Path(content).rglob("*") if p.is_file()):
            relative = path.relative_to(content).as_posix()
            add_file(contents, f"{name}/content/{relative}", path.read_bytes(), 0o100644)
    return archive


def main(argv):
    if len(argv) != 6:
        print(__doc__, file=sys.stderr)
        return 2
    branch = os.environ.get("GITHUB_HEAD_REF") or os.environ.get("GITHUB_REF_NAME") or ""
    archive = package(*argv[1:], branch=branch)
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.write(f"archive={archive.as_posix()}\n")
    print(archive)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
