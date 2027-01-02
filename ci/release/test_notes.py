"""Tests that cliff.toml gives each release its own notes and a full changelog.

The release workflow runs the same two git-cliff commands. Needs git-cliff (CI installs
it; skipped elsewhere). Run: python3 -m unittest discover -s ci/release
"""

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

CLIFF = Path(__file__).resolve().parent.parent.parent / "cliff.toml"


@unittest.skipUnless(shutil.which("git-cliff"), "git-cliff is not installed")
class ReleaseNotes(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        for step in ["feat: walk the map (#1)", "docs: explain the map (#2)", "tag v0.1.0",
                     "fix(bevy): stop clipping through rocks (#3)", "ci: faster caches (#4)",
                     "feat(sim)!: continuous positions (#5)"]:
            if step.startswith("tag "):
                self.git("tag", step.removeprefix("tag "))
            else:
                self.git("commit", "-q", "--allow-empty", "-m", step)

    def git(self, *args):
        subprocess.run(["git", "-C", str(self.repo), *args], check=True, capture_output=True)

    def cliff(self, *args):
        return subprocess.run(
            ["git-cliff", "--config", str(CLIFF), *args],
            cwd=self.repo, check=True, capture_output=True, text=True,
        ).stdout

    def test_release_notes_hold_only_the_new_version(self):
        notes = self.cliff("--unreleased", "--tag", "v0.2.0", "--strip", "all")

        self.assertIn("## [0.2.0]", notes)
        self.assertRegex(notes, r"### Added\n+- \*\*sim:\*\* \*\*Breaking:\*\* Continuous positions\n")
        self.assertRegex(notes, r"### Fixed\n+- \*\*bevy:\*\* Stop clipping through rocks\n")
        self.assertNotIn("0.1.0", notes)
        self.assertNotIn("Walk the map", notes)

    def test_non_game_changes_and_merge_suffixes_stay_out(self):
        notes = self.cliff("--unreleased", "--tag", "v0.2.0", "--strip", "all")

        self.assertNotIn("faster caches", notes)
        self.assertNotIn("(#", notes)

    def test_the_full_changelog_has_every_version_newest_first(self):
        full = self.cliff("--tag", "v0.2.0")

        self.assertIn("# Changelog", full)
        self.assertIn("\n\n## [0.2.0]", full, "a blank line separates the header and versions")
        self.assertLess(full.index("## [0.2.0]"), full.index("## [0.1.0]"))
        self.assertIn("Walk the map", full)
        self.assertNotIn("explain the map", full)


STACK_BODY = """\
* test: red tests for the reset key

Co-Authored-By: Someone <someone@example.invalid>

* feat: add a reset key

* feat: start play in the chosen trial (#205)

* test: red tests for the trial

* feat: start play in the chosen trial

---------

Co-authored-by: Someone <someone@example.invalid>

* fix(sim): stop sinking into corners (#207)

* refactor(sim): keep the tuck as a typed quantity (#217)

* feat: add a lip check

A body's prose can start with a type's letters:
features of the lip, fixed in place, perform the check.

* docs: mark 4.1 built in the roadmap (#212)

* test: answer the mutation reports (#218)

* feat(game)!: drop the old save format (#219)

---------

Co-authored-by: Someone <someone@example.invalid>
"""


@unittest.skipUnless(shutil.which("git-cliff"), "git-cliff is not installed")
class StackedSquashNotes(unittest.TestCase):
    """A stack merged top-down lands on main as one squash whose body lists each PR as
    `* type: subject (#N)`, beside the inner commits of every PR in it."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.repo = Path(tmp.name)
        self.git("init", "-q", "-b", "trunk")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.git("commit", "-q", "--allow-empty", "-m", "feat: walk the map (#1)")
        self.git("tag", "v0.1.0")
        self.git("commit", "-q", "--allow-empty", "-m", "feat: add a reset key (#204)",
                 "-m", STACK_BODY)
        self.notes = self.cliff("--unreleased", "--tag", "v0.2.0", "--strip", "all")

    def git(self, *args):
        subprocess.run(["git", "-C", str(self.repo), *args], check=True, capture_output=True)

    def cliff(self, *args):
        return subprocess.run(
            ["git-cliff", "--config", str(CLIFF), *args],
            cwd=self.repo, check=True, capture_output=True, text=True,
        ).stdout

    def entries(self):
        return [line for line in self.notes.splitlines() if line.startswith("- ")]

    def test_each_pr_in_the_stack_gets_its_own_line(self):
        self.assertRegex(self.notes, r"### Added\n+- Add a reset key\n"
                                     r"- Start play in the chosen trial\n")
        self.assertRegex(self.notes, r"### Changed\n+- \*\*sim:\*\* Keep the tuck as a typed quantity\n")
        self.assertRegex(self.notes, r"### Fixed\n+- \*\*sim:\*\* Stop sinking into corners\n")

    def test_a_breaking_pr_in_the_stack_is_marked(self):
        self.assertIn("- **game:** **Breaking:** Drop the old save format\n", self.notes)

    def test_inner_commits_and_trailers_stay_out(self):
        self.assertEqual(len(self.entries()), 5, self.notes)
        self.assertNotIn("Someone", self.notes)
        self.assertNotIn("red tests", self.notes)

    def test_prose_that_starts_like_a_type_adds_no_line(self):
        self.assertEqual(self.notes.count("Add a reset key"), 1, self.notes)

    def test_docs_and_test_prs_in_the_stack_stay_out(self):
        self.assertNotIn("roadmap", self.notes)
        self.assertNotIn("mutation", self.notes)

    def test_pr_numbers_stay_out_of_squashes_with_bodies(self):
        self.assertNotIn("(#", self.notes)


@unittest.skipUnless(shutil.which("git-cliff"), "git-cliff is not installed")
class BreakingFooter(unittest.TestCase):
    """A `BREAKING CHANGE:` footer marks its commit's line, as `type!:` does."""

    def test_a_footer_marks_the_line_breaking_once(self):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp)

            def run(*args):
                return subprocess.run(args, cwd=repo, check=True, capture_output=True,
                                      text=True).stdout

            run("git", "init", "-q", "-b", "trunk")
            run("git", "-c", "user.name=T", "-c", "user.email=t@example.invalid", "commit",
                "-q", "--allow-empty", "-m", "feat: save by slot (#9)",
                "-m", "BREAKING CHANGE: old saves no longer load")
            notes = run("git-cliff", "--config", str(CLIFF), "--unreleased", "--tag",
                        "v1.0.0", "--strip", "all")

        entries = [line for line in notes.splitlines() if line.startswith("- ")]
        self.assertEqual(entries, ["- **Breaking:** Save by slot"], notes)


if __name__ == "__main__":
    unittest.main()
