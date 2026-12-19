#!/usr/bin/env python3
"""Capture every showcase scenario with the spike (spec 0005).

Usage: capture.py <spike> <scenarios-dir> <out-dir> <prefix>
  e.g. capture.py game/bevy-spike scenarios shots pr19-abc1234-

Runs the spike once per `<scenarios-dir>/*.json`, in name order, with the scenario's
`--still` arguments (scenario.py), and writes `<out-dir>/captures.json`:
  {"scenarios": [{"name", "title", "status": "captured"|"failed", "reason"?, "stills":
                  [{"name", "file"}]}]}
A scenario that is invalid, fails, times out or leaves a still missing is marked failed
with the reason and the rest still run; the command then exits 1. CI runs it under Xvfb on
a software renderer, so a display is needed.
"""

import json
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import scenario as scenarios  # noqa: E402  (beside this file)

# Software rendering is slow; the first frames include compiling shaders.
TIMEOUT_SECONDS = 180


def _run(spike, played, out_dir, prefix, timeout):
    """The reason the spike didn't save every still, or None."""
    command = [str(spike), *scenarios.spike_arguments(played, out_dir, prefix)]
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


def capture_one(spike, path, out_dir, prefix, timeout):
    """The report entry for the scenario file at `path`."""
    try:
        played = scenarios.load(path)
    except scenarios.ScenarioError as error:
        return {"name": path.stem, "title": path.stem, "status": "failed",
                "reason": str(error), "stills": []}
    entry = {"name": played.name, "title": played.title}
    reason = _run(spike, played, out_dir, prefix, timeout)
    if reason:
        return {**entry, "status": "failed", "reason": reason, "stills": []}
    stills = [{"name": still.name, "file": scenarios.still_file(played, still, prefix)}
              for still in played.stills]
    return {**entry, "status": "captured", "stills": stills}


def capture_all(spike, scenarios_dir, out_dir, prefix, timeout=TIMEOUT_SECONDS):
    """Capture every scenario in `scenarios_dir`, in name order; return the report."""
    Path(out_dir).mkdir(parents=True, exist_ok=True)
    paths = sorted(Path(scenarios_dir).glob("*.json"))
    return {"scenarios": [capture_one(spike, path, out_dir, prefix, timeout)
                          for path in paths]}


def failed(report):
    """Whether any scenario failed."""
    return any(made["status"] != "captured" for made in report["scenarios"])


def main(argv):
    if len(argv) != 5:
        print(__doc__, file=sys.stderr)
        return 2
    _, spike, scenarios_dir, out_dir, prefix = argv
    report = capture_all(spike, scenarios_dir, out_dir, prefix)
    text = json.dumps(report, indent=2) + "\n"
    (Path(out_dir) / "captures.json").write_text(text, encoding="utf-8")
    print(text)
    return 1 if failed(report) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
