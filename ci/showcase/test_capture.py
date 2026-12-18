"""Spec 0005 R3: capturing runs every scenario and reports what it made.

The spike is replaced by a small script that writes the stills it is asked for, unless
its paths name `broken` (it exits non-zero), `missing` (it writes nothing) or `slow`
(it hangs past the timeout).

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
import sys, time
from pathlib import Path
args = sys.argv[1:]
paths = [args[i + 1].split(":", 1)[1] for i in range(0, len(args), 2)]
if any("broken" in p for p in paths):
    sys.exit(3)
if any("slow" in p for p in paths):
    time.sleep(30)
for p in paths:
    if "missing" not in p:
        Path(p).write_bytes(b"png")
"""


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
        self.spike = root / "spike"
        self.spike.write_text(FAKE_SPIKE, encoding="utf-8")
        self.spike.chmod(self.spike.stat().st_mode | stat.S_IEXEC)

    def run_capture(self):
        return capture.capture_all(self.spike, self.scenarios, self.out, "pr3-abc1234-",
                                   timeout=5)

    def test_every_scenario_is_captured_in_order(self):
        scenario_file(self.scenarios, "zeta", ["only"])
        scenario_file(self.scenarios, "alpha", ["first", "second"])
        report = self.run_capture()
        self.assertEqual(report["scenarios"], [
            {"name": "alpha", "title": "Title of alpha", "status": "captured", "stills": [
                {"name": "first", "file": "pr3-abc1234-alpha-first.png"},
                {"name": "second", "file": "pr3-abc1234-alpha-second.png"}]},
            {"name": "zeta", "title": "Title of zeta", "status": "captured", "stills": [
                {"name": "only", "file": "pr3-abc1234-zeta-only.png"}]},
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
        self.assertTrue(capture.failed(report))

    def test_an_invalid_scenario_is_reported_without_running(self):
        (self.scenarios / "bad.json").write_text("{}", encoding="utf-8")
        report = self.run_capture()
        self.assertEqual(report["scenarios"][0]["status"], "failed")
        self.assertIn("title", report["scenarios"][0]["reason"])

    def test_main_writes_the_report_and_exits_non_zero_on_a_failure(self):
        scenario_file(self.scenarios, "broken", ["still"])
        code = capture.main(["capture.py", str(self.spike), str(self.scenarios),
                             str(self.out), "pr3-abc1234-"])
        self.assertEqual(code, 1)
        report = json.loads((self.out / "captures.json").read_text(encoding="utf-8"))
        self.assertEqual(report["scenarios"][0]["name"], "broken")


if __name__ == "__main__":
    unittest.main()
