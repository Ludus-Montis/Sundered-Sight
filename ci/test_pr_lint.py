"""Tests for pr_lint.py. Run: python3 -m unittest discover -s ci"""

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("pr_lint", Path(__file__).with_name("pr_lint.py"))
pr_lint = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pr_lint)


def problems(title, branch):
    event = {"pull_request": {"title": title, "head": {"ref": branch}}}
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as file:
        json.dump(event, file)
    return pr_lint.check(Path(file.name))


class Title(unittest.TestCase):
    def test_conventional_titles_pass(self):
        for title in [
            "feat(sim): add continuous world positions",
            "chore: add root workspace",
            "fix!: reject inverted bounds",
            "test(sim): specify spatial primitives",
        ]:
            with self.subTest(title=title):
                self.assertEqual(problems(title, "feature/x"), [])

    def test_unconventional_titles_fail(self):
        for title in [
            "Add world positions",
            "feature: add positions",
            "feat:missing space",
            "feat(): empty scope",
            "feat: ",
            "Feat: capitalised type",
        ]:
            with self.subTest(title=title):
                self.assertEqual(len(problems(title, "feature/x")), 1)


class Branch(unittest.TestCase):
    def test_conventional_branches_pass(self):
        for branch in ["feature/spatial-primitives", "chore/workspace-and-checks", "fix/a1"]:
            with self.subTest(branch=branch):
                self.assertEqual(problems("chore: x", branch), [])

    def test_dependabot_branches_pass(self):
        self.assertEqual(problems("chore(deps): bump x", "dependabot/cargo/bevy-0.21"), [])

    def test_unconventional_branches_fail(self):
        for branch in [
            "claude/modest-faraday-oexb7j",
            "main",
            "feature/Spatial_Primitives",
            "feature/",
            "feature/double--dash",
        ]:
            with self.subTest(branch=branch):
                self.assertEqual(len(problems("chore: x", branch)), 1)


class BothWrong(unittest.TestCase):
    def test_reports_title_then_branch(self):
        found = problems("Bad title", "bad-branch")

        self.assertEqual(len(found), 2)
        self.assertIn("title", found[0])
        self.assertIn("branch", found[1])


if __name__ == "__main__":
    unittest.main()
