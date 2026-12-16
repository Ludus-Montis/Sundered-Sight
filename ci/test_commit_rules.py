"""Tests for commit_rules.py: one source of commit rules, and no drift between the tools.

Run: python3 -m unittest discover -s ci
"""

import importlib.util
import re
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("commit_rules", Path(__file__).with_name("commit_rules.py"))
commit_rules = importlib.util.module_from_spec(spec)
spec.loader.exec_module(commit_rules)

RULES = commit_rules.load(ROOT)


class OneSourceOfRules(unittest.TestCase):
    def test_types_come_from_committed_toml(self):
        configured = tomllib.loads((ROOT / "committed.toml").read_text())["allowed_types"]

        self.assertEqual(set(RULES.types), set(configured))

    def test_every_conventional_type_is_allowed(self):
        for commit_type in ["feat", "fix", "docs", "style", "refactor", "perf", "test",
                            "build", "ci", "chore", "revert"]:
            with self.subTest(commit_type=commit_type):
                self.assertIn(commit_type, RULES.types)

    def test_subject_length_comes_from_committed_toml(self):
        configured = tomllib.loads((ROOT / "committed.toml").read_text())["subject_length"]

        self.assertEqual(RULES.subject_length, configured)

    def test_the_changelog_handles_every_allowed_type(self):
        parsers = tomllib.loads((ROOT / "cliff.toml").read_text())["git"]["commit_parsers"]
        for commit_type in RULES.types:
            with self.subTest(commit_type=commit_type):
                self.assertTrue(
                    any(re.search(p["message"], f"{commit_type}: x") for p in parsers),
                    f"cliff.toml has no commit_parser for `{commit_type}`",
                )


class Subject(unittest.TestCase):
    def assert_ok(self, subject):
        self.assertEqual(commit_rules.subject_problems(subject, RULES), [], subject)

    def assert_problem(self, subject):
        self.assertNotEqual(commit_rules.subject_problems(subject, RULES), [], subject)

    def test_conventional_subjects_pass(self):
        self.assert_ok("ci: lint PR titles")
        self.assert_ok("feat(sim)!: drop the grid position")
        self.assert_ok("revert: undo the bounds change")

    def test_unknown_or_malformed_types_fail(self):
        self.assert_problem("wip: half done")
        self.assert_problem("Feat: capital type")
        self.assert_problem("feat : space before colon")
        self.assert_problem("feat:no space")
        self.assert_problem("feat(): empty scope")
        self.assert_problem("add a thing")

    def test_summary_rules_fail(self):
        self.assert_problem("feat: ")
        self.assert_problem("feat: Capitalised summary")
        self.assert_problem("feat: ends with a full stop.")

    def test_subject_length_is_limited(self):
        prefix = "chore: "
        at_limit = prefix + "a" * (RULES.subject_length - len(prefix))

        self.assert_ok(at_limit)
        self.assert_problem(at_limit + "a")


if __name__ == "__main__":
    unittest.main()
