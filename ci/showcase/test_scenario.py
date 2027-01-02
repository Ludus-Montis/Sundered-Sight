"""Spec 0005 R1 and spec 0007 R1: a scenario file, its inputs and clip, read or refused.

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

    def test_a_scenario_becomes_the_games_arguments(self):
        data = {"title": "T", "stills": [
            {"name": "start", "after_frames": 5}, {"name": "end", "after_frames": 40}]}
        read = scenario.load(write(self.folder, "walk", data))
        out = Path("shots")
        self.assertEqual(scenario.game_arguments(read, out, "pr7-abc1234-"), [
            "--still", f"5:{out / 'pr7-abc1234-walk-start.png'}",
            "--still", f"40:{out / 'pr7-abc1234-walk-end.png'}",
        ])

    def test_the_repositorys_scenarios_are_valid(self):
        folder = Path(__file__).resolve().parent.parent.parent / "scenarios"
        found = sorted(folder.glob("*.json"))
        self.assertTrue(found)
        for path in found:
            scenario.load(path)


    # --- Spec 0007 R1: inputs and a clip ---

    def test_inputs_are_read_as_segments_in_order(self):
        data = {**VALID, "inputs": [{"hold": [], "frames": 30},
                                    {"hold": ["d", "up"], "frames": 100}]}
        read = scenario.load(write(self.folder, "walk", data))
        self.assertEqual([(i.hold, i.frames) for i in read.inputs],
                         [((), 30), (("d", "up"), 100)])

    def test_a_bad_input_segment_is_refused(self):
        def inputs(*segments):
            return {**VALID, "inputs": list(segments)}
        self.refused(inputs({"hold": ["q"], "frames": 3}), "q")
        self.refused(inputs({"hold": ["d", "d"], "frames": 3}), "d")
        self.refused(inputs({"hold": "d", "frames": 3}), "hold")
        self.refused(inputs({"frames": 3}), "hold")
        self.refused(inputs({"hold": ["d"]}), "frames")
        self.refused(inputs({"hold": ["d"], "frames": 0}), "frames")
        self.refused(inputs({"hold": ["d"], "frames": 2.5}), "frames")
        self.refused(inputs({"hold": ["d"], "frames": True}), "frames")
        self.refused(inputs({"hold": ["d"], "frames": 3, "speed": 2}), "speed")
        self.refused({**VALID, "inputs": {"hold": ["d"], "frames": 3}}, "inputs")

    def test_the_jump_and_run_keys_can_be_held(self):
        data = {**VALID, "inputs": [{"hold": ["d", "shift", "space"], "frames": 8}]}
        read = scenario.load(write(self.folder, "jump", data))
        self.assertEqual(read.inputs[0].hold, ("d", "shift", "space"))

    def test_a_start_is_read_and_becomes_a_start_argument(self):
        data = {**VALID, "start": "guard_room"}
        read = scenario.load(write(self.folder, "guard", data))
        self.assertEqual(read.start, "guard_room")
        self.assertEqual(scenario.game_arguments(read, Path("shots"), "p-")[:2],
                         ["--start", "guard_room"])

    def test_a_bad_start_is_refused(self):
        self.refused({**VALID, "start": ""}, "start")
        self.refused({**VALID, "start": "Guard Room"}, "start")
        self.refused({**VALID, "start": 3}, "start")

    def test_a_clip_is_read(self):
        data = {**VALID, "clip": {"from_frame": 1, "frames": 300}}
        read = scenario.load(write(self.folder, "walk", data))
        self.assertEqual((read.clip.from_frame, read.clip.frames), (1, 300))

    def test_a_bad_clip_is_refused(self):
        def clip(**fields):
            return {**VALID, "clip": fields}
        self.refused(clip(frames=10), "from_frame")
        self.refused(clip(from_frame=1), "frames")
        self.refused(clip(from_frame=0, frames=10), "from_frame")
        self.refused(clip(from_frame=1.5, frames=10), "from_frame")
        self.refused(clip(from_frame=1, frames=0), "frames")
        self.refused(clip(from_frame=1, frames=601), "frames")
        self.refused(clip(from_frame=1, frames=True), "frames")
        self.refused(clip(from_frame=1, frames=10, name="walk"), "name")
        self.refused({**VALID, "clip": [1, 10]}, "clip")

    def test_a_scenario_without_inputs_or_clip_is_read_as_before(self):
        read = scenario.load(write(self.folder, "room", VALID))
        self.assertEqual(read.inputs, ())
        self.assertIsNone(read.clip)
        self.assertIsNone(read.start)
        self.assertEqual(scenario.game_arguments(read, Path("shots"), "p-"),
                         ["--still", f"30:{Path('shots') / 'p-room-room.png'}"])

    def test_inputs_become_hold_arguments(self):
        data = {**VALID, "inputs": [{"hold": [], "frames": 30},
                                    {"hold": ["d"], "frames": 100},
                                    {"hold": ["s", "left"], "frames": 20},
                                    {"hold": [], "frames": 5},
                                    {"hold": ["w"], "frames": 1}]}
        read = scenario.load(write(self.folder, "walk", data))
        self.assertEqual(scenario.game_arguments(read, Path("shots"), "p-")[2:], [
            "--hold", "31:130:d",
            "--hold", "131:150:s,left",
            "--hold", "156:156:w",
        ])

    def test_a_clip_becomes_a_clip_argument(self):
        data = {**VALID, "clip": {"from_frame": 11, "frames": 300}}
        read = scenario.load(write(self.folder, "walk", data))
        out = Path("shots")
        self.assertEqual(scenario.game_arguments(read, out, "pr7-abc1234-")[2:], [
            "--clip", f"11:310:{out / 'pr7-abc1234-walk-clip'}",
        ])
        self.assertEqual(scenario.clip_frames_dir(read, out, "pr7-abc1234-"),
                         out / "pr7-abc1234-walk-clip")
        self.assertEqual(scenario.clip_file(read, "pr7-abc1234-"), "pr7-abc1234-walk.webm")

if __name__ == "__main__":
    unittest.main()
