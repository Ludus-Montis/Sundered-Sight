"""Spec 0005 R3 and spec 0006 R6: capturing runs every scenario and reports what it made.

The spike is replaced by a small script that logs its arguments and writes the stills and
clip frames it is asked for, unless its paths name `broken` (it exits non-zero), `missing`
(it writes no stills), `frameless` (it writes no clip frames) or `slow` (it hangs past the
timeout). ffmpeg is replaced by one that
writes its output, unless the frames' folder names `unencodable`.

Run: python3 -m unittest discover -s ci/showcase -p 'test_*.py'
"""

import importlib.util
import json
import stat
import sys
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("capture", Path(__file__).with_name("capture.py"))
capture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capture)

FAKE_SPIKE = f"""#!{sys.executable}
import json, sys, time
from pathlib import Path
args = sys.argv[1:]
Path(__file__).with_name("spike-args.json").write_text(json.dumps(args))
pairs = list(zip(args[0::2], args[1::2]))
paths = [value.split(":", 1)[1] for flag, value in pairs if flag == "--still"]
clips = [value.split(":", 2) for flag, value in pairs if flag == "--clip"]
if any("broken" in p for p in paths):
    sys.exit(3)
if any("slow" in p for p in paths):
    time.sleep(30)
for p in paths:
    if "missing" not in p:
        Path(p).write_bytes(b"png")
for first, last, folder in clips:
    if "frameless" not in folder:
        Path(folder).mkdir(parents=True, exist_ok=True)
        for i in range(int(last) - int(first) + 1):
            (Path(folder) / f"frame{{i:06d}}.png").write_bytes(b"png")
"""

FAKE_FFMPEG = f"""#!{sys.executable}
import sys
from pathlib import Path
args = sys.argv[1:]
if "unencodable" in args[args.index("-i") + 1]:
    sys.exit(1)
Path(args[-1]).write_bytes(b"webm")
"""


def executable(path, text):
    path.write_text(text, encoding="utf-8")
    path.chmod(path.stat().st_mode | stat.S_IEXEC)
    return path


def scenario_file(folder, name, stills):
    data = {"title": f"Title of {name}",
            "stills": [{"name": s, "after_frames": 10} for s in stills]}
    (folder / f"{name}.json").write_text(json.dumps(data), encoding="utf-8")


class CaptureTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.scenarios = root / "scenarios"
        self.scenarios.mkdir()
        self.out = root / "out"
        self.spike = executable(root / "spike", FAKE_SPIKE)
        self.ffmpeg = executable(root / "ffmpeg", FAKE_FFMPEG)
        self.spike_args = root / "spike-args.json"

    def run_capture(self):
        return capture.capture_all(self.spike, self.scenarios, self.out, "pr3-abc1234-",
                                   timeout=5, ffmpeg=self.ffmpeg)

    def test_every_scenario_is_captured_in_order(self):
        scenario_file(self.scenarios, "zeta", ["only"])
        scenario_file(self.scenarios, "alpha", ["first", "second"])
        report = self.run_capture()
        self.assertEqual(report["scenarios"], [
            {"name": "alpha", "title": "Title of alpha", "status": "captured", "stills": [
                {"name": "first", "file": "pr3-abc1234-alpha-first.png"},
                {"name": "second", "file": "pr3-abc1234-alpha-second.png"}], "clip": None},
            {"name": "zeta", "title": "Title of zeta", "status": "captured", "stills": [
                {"name": "only", "file": "pr3-abc1234-zeta-only.png"}], "clip": None},
        ])
        self.assertTrue((self.out / "pr3-abc1234-zeta-only.png").is_file())
        self.assertFalse(capture.failed(report))

    def test_a_failed_scenario_is_reported_and_the_rest_still_run(self):
        for name in ("broken", "missing", "slow", "works"):
            scenario_file(self.scenarios, name, ["still"])
        report = self.run_capture()
        by_name = {made["name"]: made for made in report["scenarios"]}
        self.assertEqual(by_name["works"]["status"], "captured")
        for name, word in (("broken", "exit"), ("missing", "missing"), ("slow", "time")):
            self.assertEqual(by_name[name]["status"], "failed", name)
            self.assertIn(word, by_name[name]["reason"], name)
            self.assertEqual(by_name[name]["stills"], [], name)
            self.assertIsNone(by_name[name]["clip"], name)
        self.assertTrue(capture.failed(report))

    def test_an_invalid_scenario_is_reported_without_running(self):
        (self.scenarios / "bad.json").write_text("{}", encoding="utf-8")
        report = self.run_capture()
        self.assertEqual(report["scenarios"][0]["status"], "failed")
        self.assertIn("title", report["scenarios"][0]["reason"])

    def test_main_writes_the_report_and_exits_non_zero_on_a_failure(self):
        scenario_file(self.scenarios, "broken", ["still"])
        code = capture.main(["capture.py", str(self.spike), str(self.scenarios),
                             str(self.out), "pr3-abc1234-", str(self.ffmpeg)])
        self.assertEqual(code, 1)
        report = json.loads((self.out / "captures.json").read_text(encoding="utf-8"))
        self.assertEqual(report["scenarios"][0]["name"], "broken")


    # --- Spec 0006 R6: clips ---

    def clip_scenario(self, name, frames=3):
        data = {"title": f"Title of {name}", "stills": [{"name": "still", "after_frames": 1}],
                "inputs": [{"hold": ["d"], "frames": 2}],
                "clip": {"from_frame": 1, "frames": frames}}
        (self.scenarios / f"{name}.json").write_text(json.dumps(data), encoding="utf-8")

    def test_a_scenario_with_a_clip_reports_its_clip_file(self):
        self.clip_scenario("walk")
        (made,) = self.run_capture()["scenarios"]
        self.assertEqual(made["status"], "captured", made.get("reason"))
        self.assertEqual(made["clip"], "pr3-abc1234-walk.webm")
        self.assertTrue((self.out / "pr3-abc1234-walk.webm").is_file())
        spike_args = json.loads(self.spike_args.read_text(encoding="utf-8"))
        self.assertIn("--hold", spike_args)
        self.assertIn("--clip", spike_args)

    def test_a_missing_or_unencoded_clip_fails_its_scenario(self):
        self.clip_scenario("frameless")
        self.clip_scenario("unencodable")
        self.clip_scenario("works")
        report = self.run_capture()
        by_name = {made["name"]: made for made in report["scenarios"]}
        self.assertEqual(by_name["works"]["status"], "captured")
        for name, word in (("frameless", "frame"), ("unencodable", "ffmpeg")):
            self.assertEqual(by_name[name]["status"], "failed", name)
            self.assertIn(word, by_name[name]["reason"], name)
            self.assertIsNone(by_name[name]["clip"], name)
        self.assertTrue(capture.failed(report))

    def test_a_clip_gives_the_spike_more_time(self):
        self.clip_scenario("walk", frames=300)
        scenario_file(self.scenarios, "room", ["still"])
        walk = capture.scenarios.load(self.scenarios / "walk.json")
        room = capture.scenarios.load(self.scenarios / "room.json")
        self.assertEqual(capture.spike_timeout(walk, 180), 480)
        self.assertEqual(capture.spike_timeout(room, 180), 180)

if __name__ == "__main__":
    unittest.main()
