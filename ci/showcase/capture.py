#!/usr/bin/env python3
"""Capture every showcase scenario with the spike (specs 0005 and 0006).

Usage: capture.py <spike> <scenarios-dir> <out-dir> <prefix> [<ffmpeg>]
  e.g. capture.py game/bevy-spike scenarios shots pr19-abc1234-

Runs the spike once per `<scenarios-dir>/*.json`, in name order, with the scenario's
arguments (scenario.py), encodes a scenario's clip frames as `<prefix><scenario>.webm`
(clip.py), and writes `<out-dir>/captures.json`:
  {"scenarios": [{"name", "title", "status": "captured"|"failed", "reason"?, "stills":
                  [{"name", "file"}], "clip": "<file>"|null}]}
A scenario that is invalid, fails, times out, leaves a still or clip frame missing, or
whose clip doesn't encode is marked failed with the reason and the rest still run; the
command then exits 1. CI runs it under Xvfb on a software renderer, so a display is needed.
"""

import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clip as clips  # noqa: E402  (beside this file)
import scenario as scenarios  # noqa: E402  (beside this file)

# Software rendering is slow; the first frames include compiling shaders.
TIMEOUT_SECONDS = 180
# Each clip frame is also saved as a PNG, on the same slow renderer.
SECONDS_PER_CLIP_FRAME = 1


def spike_timeout(played, timeout):
    """How long the spike may take for `played`: `timeout`, plus time for its clip."""
    frames = played.clip.frames if played.clip is not None else 0
    return timeout + frames * SECONDS_PER_CLIP_FRAME


def _run(spike, played, out_dir, prefix, timeout):
    """The reason the spike didn't save every still, or None."""
    command = [str(spike), *scenarios.spike_arguments(played, out_dir, prefix)]
    timeout = spike_timeout(played, timeout)
    try:
        finished = subprocess.run(command, timeout=timeout, check=False)
    except subprocess.TimeoutExpired:
        return f"the spike timed out after {timeout} s"
    except OSError as error:
        return f"the spike didn't start: {error}"
    if finished.returncode != 0:
        return f"the spike exited with code {finished.returncode}"
    missing = [scenarios.still_file(played, still, prefix) for still in played.stills
               if not (Path(out_dir) / scenarios.still_file(played, still, prefix)).is_file()]
    return f"stills missing: {', '.join(missing)}" if missing else None


def _encode(played, out_dir, prefix, ffmpeg):
    """The reason the scenario's clip wasn't made, or None."""
    frames_dir = scenarios.clip_frames_dir(played, out_dir, prefix)
    expected = played.clip.frames
    found = len(list(frames_dir.glob("frame*.png"))) if frames_dir.is_dir() else 0
    if found != expected:
        return f"clip frames missing: {found} of {expected} saved"
    return clips.encode(frames_dir, Path(out_dir) / scenarios.clip_file(played, prefix),
                        ffmpeg=ffmpeg)


def _failed(entry, reason):
    return {**entry, "status": "failed", "reason": reason, "stills": [], "clip": None}


def capture_one(spike, path, out_dir, prefix, timeout, ffmpeg="ffmpeg"):
    """The report entry for the scenario file at `path`."""
    try:
        played = scenarios.load(path)
    except scenarios.ScenarioError as error:
        return _failed({"name": path.stem, "title": path.stem}, str(error))
    entry = {"name": played.name, "title": played.title}
    reason = _run(spike, played, out_dir, prefix, timeout)
    if not reason and played.clip is not None:
        reason = _encode(played, out_dir, prefix, ffmpeg)
    if reason:
        return _failed(entry, reason)
    stills = [{"name": still.name, "file": scenarios.still_file(played, still, prefix)}
              for still in played.stills]
    made = scenarios.clip_file(played, prefix) if played.clip is not None else None
    return {**entry, "status": "captured", "stills": stills, "clip": made}


def capture_all(spike, scenarios_dir, out_dir, prefix, timeout=TIMEOUT_SECONDS,
                ffmpeg="ffmpeg"):
    """Capture every scenario in `scenarios_dir`, in name order; return the report."""
    Path(out_dir).mkdir(parents=True, exist_ok=True)
    paths = sorted(Path(scenarios_dir).glob("*.json"))
    return {"scenarios": [capture_one(spike, path, out_dir, prefix, timeout, ffmpeg)
                          for path in paths]}


def failed(report):
    """Whether any scenario failed."""
    return any(made["status"] != "captured" for made in report["scenarios"])


def main(argv):
    if len(argv) not in (5, 6):
        print(__doc__, file=sys.stderr)
        return 2
    _, spike, scenarios_dir, out_dir, prefix, *ffmpeg = argv
    report = capture_all(spike, scenarios_dir, out_dir, prefix,
                         ffmpeg=ffmpeg[0] if ffmpeg else "ffmpeg")
    text = json.dumps(report, indent=2) + "\n"
    (Path(out_dir) / "captures.json").write_text(text, encoding="utf-8")
    print(text)
    return 1 if failed(report) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
