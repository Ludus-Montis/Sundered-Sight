#!/usr/bin/env python3
"""Make the playable zip a release attaches: the game binary and a README, in one folder.

Usage: package.py <binary> <version> <platform> <commit> <out-dir>
  e.g. package.py target/release/sundered-sight.exe 0.2.0 windows-x86_64 abc1234 dist
Prints the zip's path, and writes `archive=<path>` to $GITHUB_OUTPUT when set.
The same script runs on the Windows and Linux runners, so both zips have one layout.
"""

import os
import sys
import zipfile
from pathlib import Path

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


def package(binary, version, platform, commit, out_dir):
    """Write `sundered-sight-<version>-<platform>.zip` into `out_dir`; return its path."""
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
        game = zipfile.ZipInfo(f"{name}/{binary.name}")
        game.external_attr = 0o100755 << 16
        game.compress_type = zipfile.ZIP_DEFLATED
        contents.writestr(game, binary.read_bytes())
        notes = zipfile.ZipInfo(f"{name}/README.txt")
        notes.external_attr = 0o100644 << 16
        notes.compress_type = zipfile.ZIP_DEFLATED
        contents.writestr(notes, readme)
    return archive


def main(argv):
    if len(argv) != 6:
        print(__doc__, file=sys.stderr)
        return 2
    archive = package(*argv[1:])
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as file:
            file.write(f"archive={archive.as_posix()}\n")
    print(archive)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
