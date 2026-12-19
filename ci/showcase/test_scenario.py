"""Spec 0005 R1: a scenario file is read, or refused with the reason.

Run: python3 -m unittest discover -s ci/showcase -p 'test_*.py'
"""

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("scenario", Path(__file__).with_name("scenario.py"))
scenario = importlib.util.module_from_spec(spec)
spec.loader.exec_module(scenario)

VALID = {"title": "The room", "stills": [{"name": "room", "after_frames": 30}]}


def write(folder, name, data):
    path = Path(folder) / f"{name}.json"
    path.write_text(json.dumps(data), encoding="utf-8")
    return path


class ScenarioTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.folder = Path(tmp.name)

    def refused(self, data, *words):
        with self.assertRaises(scenario.ScenarioError) as raised:
            scenario.load(write(self.folder, "bad", data))
        for word in words:
            self.assertIn(word, str(raised.exception))

    def test_a_valid_scenario_is_read(self):
        data = {"title": "Two moments", "stills": [
            {"name": "start", "after_frames": 1}, {"name": "later", "after_frames": 90}]}
        read = scenario.load(write(self.folder, "the-room", data))
        self.assertEqual(read.name, "the-room")
        self.assertEqual(read.title, "Two moments")
        self.assertEqual([(s.name, s.after_frames) for s in read.stills],
                         [("start", 1), ("later", 90)])

    def test_a_missing_or_unknown_key_is_refused(self):
        self.refused({"stills": VALID["stills"]}, "title")
        self.refused({"title": "No stills"}, "stills")
        self.refused({"title": "Empty", "stills": []}, "stills")
        self.refused({**VALID, "inputs": []}, "inputs")
        self.refused({"title": "", "stills": VALID["stills"]}, "title")
        self.refused(["not", "an", "object"], "object")

    def test_a_bad_still_is_refused(self):
        def still(**fields):
            return {"title": "T", "stills": [fields]}
        self.refused(still(after_frames=3), "name")
        self.refused(still(name="Not Kebab", after_frames=3), "Not Kebab")
        self.refused(still(name="room"), "after_frames")
        self.refused(still(name="room", after_frames=0), "after_frames")
        self.refused(still(name="room", after_frames=2.5), "after_frames")
        self.refused(still(name="room", after_frames=True), "after_frames")
        self.refused(still(name="room", after_frames=3, clip=True), "clip")
        self.refused({"title": "T", "stills": [{"name": "a", "after_frames": 1},
                                               {"name": "a", "after_frames": 2}]}, "a")

    def test_a_scenario_file_must_have_a_kebab_case_name(self):
        with self.assertRaises(scenario.ScenarioError):
            scenario.load(write(self.folder, "The_Room", VALID))

    def test_a_scenario_becomes_the_spikes_arguments(self):
        data = {"title": "T", "stills": [
            {"name": "start", "after_frames": 5}, {"name": "end", "after_frames": 40}]}
        read = scenario.load(write(self.folder, "walk", data))
        out = Path("shots")
        self.assertEqual(scenario.spike_arguments(read, out, "pr7-abc1234-"), [
            "--still", f"5:{out / 'pr7-abc1234-walk-start.png'}",
            "--still", f"40:{out / 'pr7-abc1234-walk-end.png'}",
        ])

    def test_the_repositorys_scenarios_are_valid(self):
        folder = Path(__file__).resolve().parent.parent.parent / "scenarios"
        found = sorted(folder.glob("*.json"))
        self.assertTrue(found)
        for path in found:
            scenario.load(path)


if __name__ == "__main__":
    unittest.main()
