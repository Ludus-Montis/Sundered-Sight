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


if __name__ == "__main__":
    unittest.main()
