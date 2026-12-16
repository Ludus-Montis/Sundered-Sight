"""Tests for version.py: which merges release, and the semantic version they get.

Decision 0004: game changes release (feat, fix, perf, breaking); breaking bumps minor
while 0.x. Run: python3 -m unittest discover -s ci/release
"""

import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("version", Path(__file__).with_name("version.py"))
version = importlib.util.module_from_spec(spec)
spec.loader.exec_module(version)


def next_after(current, *messages):
    return version.next_version(current, list(messages))


class WhatReleases(unittest.TestCase):
    def test_game_changes_release(self):
        for message in ["feat: a", "fix: b", "perf: c", "feat(sim)!: d", "refactor!: e"]:
            with self.subTest(message=message):
                self.assertIsNotNone(next_after("0.3.1", message))

    def test_other_changes_do_not(self):
        for message in ["docs: a", "chore: b", "ci: c", "test(sim): d", "style: e",
                        "refactor: f", "build: g", "revert: h", "not conventional at all"]:
            with self.subTest(message=message):
                self.assertIsNone(next_after("0.3.1", message))

    def test_nothing_to_release_when_there_are_no_commits(self):
        self.assertIsNone(next_after("0.3.1"))


class Bumps(unittest.TestCase):
    def test_fix_and_perf_bump_patch(self):
        self.assertEqual(next_after("0.3.1", "fix: a"), "0.3.2")
        self.assertEqual(next_after("0.3.1", "perf: a"), "0.3.2")

    def test_feat_bumps_minor_and_resets_patch(self):
        self.assertEqual(next_after("0.3.1", "feat: a"), "0.4.0")
        self.assertEqual(next_after("1.2.3", "feat: a"), "1.3.0")

    def test_the_largest_bump_wins(self):
        self.assertEqual(next_after("0.3.1", "fix: a", "feat: b", "docs: c"), "0.4.0")

    def test_breaking_bumps_minor_while_zero(self):
        self.assertEqual(next_after("0.3.1", "feat!: a"), "0.4.0")
        self.assertEqual(next_after("0.3.1", "fix(sim)!: a"), "0.4.0")

    def test_breaking_bumps_major_from_one(self):
        self.assertEqual(next_after("1.2.3", "feat!: a"), "2.0.0")

    def test_a_breaking_change_footer_counts(self):
        message = "feat: a\n\nBREAKING CHANGE: positions are now metres"

        self.assertEqual(next_after("1.2.3", message), "2.0.0")

    def test_the_first_release_starts_from_zero(self):
        self.assertEqual(next_after(None, "feat: a"), "0.1.0")
        self.assertEqual(next_after(None, "fix: a"), "0.0.1")

    def test_squash_merge_suffix_is_fine(self):
        self.assertEqual(next_after("0.3.1", "feat(sim): add positions (#12)"), "0.4.0")


class Tags(unittest.TestCase):
    def test_reads_version_tags(self):
        self.assertEqual(version.from_tag("v0.3.1"), "0.3.1")
        self.assertEqual(version.from_tag("v10.0.12"), "10.0.12")

    def test_ignores_other_tags(self):
        for tag in ["0.3.1", "v0.3", "v0.3.1-rc1", "release-1", "v01.2.3"]:
            with self.subTest(tag=tag):
                self.assertIsNone(version.from_tag(tag))


class PlanInARealRepository(unittest.TestCase):
    """The git half: tags and commit messages as `git` really returns them."""

    def repo_with(self, *steps):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        repo = Path(tmp.name)
        run = lambda *args: subprocess.run(["git", "-C", str(repo), *args], check=True,
                                           capture_output=True)
        run("init", "-q", "-b", "main")
        run("config", "user.name", "Test")
        run("config", "user.email", "test@example.invalid")
        for step in steps:
            if step.startswith("tag "):
                run("tag", step.removeprefix("tag "))
            else:
                run("commit", "-q", "--allow-empty", "-m", step)
        return repo

    def plan(self, repo):
        previous = version.latest_tag(repo)
        return previous, version.next_version(
            version.from_tag(previous) if previous else None,
            version.messages_since(previous, repo),
        )

    def test_every_commit_since_the_start_counts_before_the_first_tag(self):
        repo = self.repo_with("chore: set up", "feat: first thing", "docs: notes")

        self.assertEqual(self.plan(repo), (None, "0.1.0"))

    def test_only_commits_since_the_latest_tag_count(self):
        repo = self.repo_with("feat: a", "tag v0.1.0", "fix: b", "tag v0.1.1", "docs: c")

        self.assertEqual(self.plan(repo), ("v0.1.1", None))

    def test_the_highest_version_tag_wins_over_the_newest(self):
        repo = self.repo_with("feat: a", "tag v0.10.0", "tag v0.9.0", "fix: b")

        self.assertEqual(self.plan(repo), ("v0.10.0", "0.10.1"))


if __name__ == "__main__":
    unittest.main()
