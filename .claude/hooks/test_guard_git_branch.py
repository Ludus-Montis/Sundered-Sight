"""Tests for the guard_git_branch hook's rules (problem()), with the branch stubbed."""

import importlib.util
import shlex
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("guard", Path(__file__).with_name("guard_git_branch.py"))
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)


def check(command, branch):
    for segment in guard.SEPARATORS.split(guard.REDIRECT.sub(" ", command)):
        try:
            words = shlex.split(segment)
        except ValueError:
            words = segment.split()
        reason = guard.problem(words, branch_of=lambda cwd: branch)
        if reason:
            return reason
    return None


class GuardGitBranchTests(unittest.TestCase):
    def test_allowed(self):
        for command, branch in [
            ("git commit -m 'feat: x'", "feature/scheduler"),
            ("git push -u origin chore/project-initialisation", "chore/project-initialisation"),
            ("git push", "fix/wound-depth"),
            ("git push origin HEAD", "feature/journal-view"),
            ("git status", "main"),
            ("git checkout -b feature/x", "main"),
            ("git pull origin main", "main"),
            ("git push -u origin chore/x 2>&1 | tail -2", "chore/x"),
            ("git push origin fix/y > /tmp/log 2>> err", "fix/y"),
        ]:
            with self.subTest(command=command, branch=branch):
                self.assertIsNone(check(command, branch))

    def test_blocked(self):
        for command, branch in [
            ("git commit -m 'feat: x'", "main"),
            ("git -C /repo commit -am x", "main"),
            ("git push origin main", "feature/x"),
            ("git push origin HEAD:main", "feature/x"),
            ("git push origin feature/x:refs/heads/main", "feature/x"),
            ("git push", "main"),
            ("git push -u origin claude/festive-hopper", "claude/festive-hopper"),
            ("git push", "my-branch"),
            ("git push origin HEAD", "Feature/Bad_Name"),
            ("git log && git push origin main 2>&1", "feature/x"),
        ]:
            with self.subTest(command=command, branch=branch):
                self.assertIsNotNone(check(command, branch))


class TextThatOnlyMentionsGit(unittest.TestCase):
    """A heredoc body or a quoted argument is text, not a command that runs."""

    def test_mentions_are_allowed(self):
        for command, branch in [
            ("cat > notes.md <<'EOF'\ngit push origin main\nEOF", "feature/x"),
            ("cat > notes.md <<'EOF'\nThen: git commit -m x\nEOF", "main"),
            ('echo "first git log && git push origin main"', "feature/x"),
            ("git commit -m 'docs: say why; git push origin main is refused'", "feature/x"),
            ("python3 - <<'EOF'\nrun('git push origin claude/x')\nEOF", "feature/x"),
        ]:
            with self.subTest(command=command, branch=branch):
                self.assertIsNone(check(command, branch))

    def test_real_calls_are_still_blocked(self):
        for command, branch in [
            ("(cd repo && git push origin main)", "feature/x"),
            ('echo "$(git push origin main)"', "feature/x"),
            ('B=main; git push origin "$B"', "feature/x"),
            ('git push origin "$BRANCH"', "feature/x"),
            ("bash -c 'git push origin main'", "feature/x"),
            ("bash <<'EOF'\ngit push origin main\nEOF", "feature/x"),
            ("if true; then git push origin main; fi", "feature/x"),
            ("cat > m <<'EOF'\nhello\nEOF\ngit commit -m x", "main"),
        ]:
            with self.subTest(command=command, branch=branch):
                self.assertIsNotNone(check(command, branch))


if __name__ == "__main__":
    unittest.main()
