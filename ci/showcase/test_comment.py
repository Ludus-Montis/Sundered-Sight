"""Spec 0005 R4: the PR comment shows the stills, or says the capture failed.

Run: python3 -m unittest discover -s ci/showcase -p 'test_*.py'
"""

import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("comment", Path(__file__).with_name("comment.py"))
comment = importlib.util.module_from_spec(spec)
spec.loader.exec_module(comment)

SHA = "abc1234def5678"
RUN = "https://github.com/o/r/actions/runs/1"
BASE = "https://github.com/o/r/releases/download/showcase-prs"
REPORT = {"scenarios": [
    {"name": "the-room", "title": "The room from spec 0003", "status": "captured",
     "stills": [{"name": "room", "file": "pr3-abc1234-the-room-room.png"}]},
]}
FAILED = {"scenarios": [
    *REPORT["scenarios"],
    {"name": "walk", "title": "Walking", "status": "failed",
     "reason": "the spike timed out after 120 s", "stills": []},
]}


class CommentTest(unittest.TestCase):
    def test_the_comment_is_marked(self):
        self.assertTrue(comment.body(REPORT, SHA, BASE, RUN).startswith(comment.MARKER))
        self.assertTrue(comment.failed(SHA, RUN).startswith(comment.MARKER))

    def test_the_comment_shows_each_scenarios_stills(self):
        text = comment.body(REPORT, SHA, BASE, RUN)
        self.assertIn("abc1234", text)
        self.assertNotIn(SHA, text)
        self.assertIn("The room from spec 0003", text)
        self.assertIn(f"![room]({BASE}/pr3-abc1234-the-room-room.png)", text)
        self.assertIn(RUN, text)

    def test_failures_are_said_in_the_comment(self):
        text = comment.body(FAILED, SHA, BASE, RUN)
        self.assertIn("Walking", text)
        self.assertIn("the spike timed out after 120 s", text)
        whole = comment.failed(SHA, RUN)
        self.assertIn("abc1234", whole)
        self.assertIn("failed", whole)
        self.assertIn(RUN, whole)
        self.assertIn("checks", whole)


if __name__ == "__main__":
    unittest.main()
