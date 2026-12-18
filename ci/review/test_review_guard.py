"""Tests for review_guard.py: the CI reviewer reads the checkout and writes nothing
(Decision 0007).

Run: python3 -m unittest discover -s ci/review
"""

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

GUARD = Path(__file__).with_name("review_guard.py")


class ReviewGuard(unittest.TestCase):
    def setUp(self):
        # Python also exits 2 for a missing script, which would pass every block test.
        self.assertTrue(GUARD.is_file(), f"{GUARD.name} is missing")
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name).resolve()
        (self.root / ".git").mkdir()
        (self.root / "src").mkdir()

    def tearDown(self):
        self.directory.cleanup()

    def run_guard(self, tool, **tool_input):
        event = {"tool_name": tool, "tool_input": tool_input, "cwd": str(self.root)}
        return subprocess.run(
            [sys.executable, str(GUARD), str(self.root)], input=json.dumps(event),
            text=True, capture_output=True, check=False,
        )

    def assert_allowed(self, tool, **tool_input):
        result = self.run_guard(tool, **tool_input)
        self.assertEqual(result.returncode, 0, (tool, tool_input, result.stderr))

    def assert_blocked(self, tool, **tool_input):
        result = self.run_guard(tool, **tool_input)
        self.assertEqual(result.returncode, 2, (tool, tool_input))
        self.assertTrue(result.stderr.strip(), "a block explains itself to Claude")

    # Writing: never. The review comes back as structured output.

    def test_every_file_writing_tool_is_blocked(self):
        for tool in ("Write", "Edit", "MultiEdit", "NotebookEdit"):
            self.assert_blocked(tool, file_path=str(self.root / "review.md"))

    # Reading: inside the checkout, never its .git folder.

    def test_reading_inside_the_checkout_is_allowed(self):
        self.assert_allowed("Read", file_path=str(self.root / "src" / "lib.rs"))
        self.assert_allowed("Read", file_path="src/lib.rs")

    def test_reading_outside_the_checkout_is_blocked(self):
        self.assert_blocked("Read", file_path="/etc/passwd")
        self.assert_blocked("Read", file_path=str(self.root / ".." / "secrets"))
        self.assert_blocked("Read", file_path="~/.claude/.credentials.json")

    def test_reading_git_internals_is_blocked(self):
        self.assert_blocked("Read", file_path=str(self.root / ".git" / "config"))
        self.assert_blocked("Read", file_path=".git/config")

    def test_searching_inside_the_checkout_is_allowed(self):
        self.assert_allowed("Grep", pattern="fn sample")
        self.assert_allowed("Grep", pattern="fn sample", path="src")
        self.assert_allowed("Glob", pattern="**/*.rs")
        self.assert_allowed("Glob", pattern="*.rs", path=str(self.root / "src"))

    def test_searching_outside_the_checkout_is_blocked(self):
        self.assert_blocked("Grep", pattern="token", path="/home")
        self.assert_blocked("Grep", pattern="token", path=".git")
        self.assert_blocked("Glob", pattern="*", path="/")
        self.assert_blocked("Glob", pattern="/etc/*")
        self.assert_blocked("Glob", pattern="../**/*")
        self.assert_blocked("Grep", pattern="x", glob="../*")

    # Commands: plain git diff, log and show, and gh pr view.

    def test_reading_commands_are_allowed(self):
        for command in (
            "git diff abc123...def456",
            "git diff abc123...def456 -- crates/game-sim",
            "git diff --stat origin/main...HEAD",
            "git diff --name-only HEAD~1",
            "git diff -U10 HEAD~1 -- ci/review/review_guard.py",
            "git log --oneline -5",
            "git log -n 3 --format='%h %s' -- CLAUDE.md",
            "git log --max-count=10 --first-parent --no-merges",
            "git show abc123:CLAUDE.md",
            "git show --stat HEAD",
            "gh pr view 7",
            "gh pr view 7 --json title,body",
            "gh pr view 7 --comments",
        ):
            self.assert_allowed("Bash", command=command)

    def test_other_commands_are_blocked(self):
        self.assert_blocked("Bash", command="cat /etc/passwd")
        self.assert_blocked("Bash", command="gh api repos/x/y")
        self.assert_blocked("Bash", command="git push origin HEAD")
        self.assert_blocked("Bash", command="git -c core.pager=sh diff")
        self.assert_blocked("Bash", command="git diff-tree HEAD")

    def test_chained_or_redirected_commands_are_blocked(self):
        self.assert_blocked("Bash", command="git diff && cat /etc/passwd")
        self.assert_blocked("Bash", command="git log; env")
        self.assert_blocked("Bash", command="git diff | sh")
        self.assert_blocked("Bash", command="git show $(cat ~/.token)")
        self.assert_blocked("Bash", command="git diff > notes.md")
        self.assert_blocked("Bash", command="git log\nenv")
        self.assert_blocked("Bash", command="git log --format='%h")

    def test_flags_outside_the_allowlist_are_blocked(self):
        for command in (
            "git diff --no-index /etc/passwd src/lib.rs",
            "git diff --output=notes.md",
            "git log --output notes.md",
            "git diff --ext-diff",
            "git diff -O/etc/passwd",
            "git diff --orderfile=/etc/passwd",
            "git diff --textconv",
            "git log --format=%h -n",
            "gh pr view 7 --web",
            "gh pr view 7 --repo other/repo",
            "gh pr view 7 --jq .body",
        ):
            self.assert_blocked("Bash", command=command)

    def test_paths_outside_the_checkout_are_blocked(self):
        self.assert_blocked("Bash", command="git diff HEAD -- /etc/passwd")
        self.assert_blocked("Bash", command="git log -- ../other")
        self.assert_blocked("Bash", command="git show ~/notes")

    # Anything else (the action's own tools, structured output) is not this guard's call.

    def test_other_tools_pass_through(self):
        self.assert_allowed("StructuredOutput", review="Verdict: approve")
        self.assert_allowed("TodoWrite", todos=[])


if __name__ == "__main__":
    unittest.main()
