"""Tests for guard_commit_messages.py, with git and committed stubbed."""

import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "guard", Path(__file__).with_name("guard_commit_messages.py")
)
guard = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guard)

GOOD = "chore: tidy the hooks\n\nBody line.\n"
BAD_TYPE = "wip: half done\n"
TOO_LONG = "chore: " + "a" * 80 + "\n"
NUMBER = "docs: number the Decision after PR #80\n"


def problems(command, messages, committed=None):
    """Problems the guard finds for `command`, given the unpushed commits' messages."""
    return guard.problems_for(
        command,
        unpushed=lambda: [(f"sha{i}", m) for i, m in enumerate(messages)],
        committed=committed,
    )


class OnlyPushesAreChecked(unittest.TestCase):
    def test_commands_other_than_push_pass_even_with_bad_commits(self):
        for command in ["git status", "git commit -m 'chore: x'", "echo git push", "git log"]:
            with self.subTest(command=command):
                self.assertEqual(problems(command, [BAD_TYPE]), [])

    def test_a_push_in_a_chain_is_checked(self):
        self.assertNotEqual(problems("git add -A && git push -u origin fix/x 2>&1", [BAD_TYPE]), [])


class WithoutCommitted(unittest.TestCase):
    def test_good_messages_pass(self):
        self.assertEqual(problems("git push", [GOOD, GOOD]), [])

    def test_each_bad_message_is_reported_with_its_commit(self):
        found = problems("git push", [GOOD, BAD_TYPE, TOO_LONG])

        self.assertEqual(len(found), 2)
        self.assertIn("sha1", found[0])
        self.assertIn("sha2", found[1])

    def test_a_subject_committed_calls_non_imperative_is_blocked(self):
        found = problems("git push", [NUMBER])

        self.assertEqual(len(found), 1)
        self.assertIn("imperative", found[0])


class CommitMessagesAreCheckedWhenCommitting(unittest.TestCase):
    """A bad message is caught before it is committed, so nothing pushed needs rewording."""

    def test_a_bad_message_given_with_m_is_blocked(self):
        for command in ["git commit -m 'docs: number the Decision after PR #80'",
                        "git add -A && git commit -am 'docs: number the Decision'",
                        "git commit --message='docs: number the Decision'",
                        "git -C . commit -q -m 'wip: half done' -m 'Body.'"]:
            with self.subTest(command=command):
                self.assertNotEqual(problems(command, []), [])

    def test_a_good_message_passes(self):
        for command in ["git commit -m 'docs: give the Decision its number' -m 'Body.'",
                        "git commit --amend --no-edit", "git commit"]:
            with self.subTest(command=command):
                self.assertEqual(problems(command, []), [])

    def test_a_heredoc_message_is_checked(self):
        command = (
            "git commit -m \"$(cat <<'EOF'\n"
            "docs: number the Decision after PR #80\n\nBody line.\nEOF\n)\""
        )

        found = problems(command, [])

        self.assertEqual(len(found), 1)
        self.assertIn("imperative", found[0])

    def test_a_heredoc_on_stdin_is_checked(self):
        command = "git commit -F - <<'EOF'\ndocs: number the Decision\nEOF"

        self.assertNotEqual(problems(command, []), [])

    def test_a_heredoc_for_another_command_is_not_the_message(self):
        command = "git commit -m 'chore: tidy' && cat <<'EOF'\ndocs: number it\nEOF"

        self.assertEqual(problems(command, []), [])

    def test_commit_mentioned_in_quoted_text_is_not_a_commit(self):
        for command in ["python3 - <<'EOF'\n# runs `git commit -m` here\nprint(1)\nEOF",
                        "python3 - <<'EOF'\nc = \"git commit -F - <<'X'\\nwip\\nX\"\nEOF"]:
            with self.subTest(command=command):
                self.assertEqual(problems(command, []), [])

    def test_a_commit_after_cd_takes_its_heredoc(self):
        command = "cd repo && git commit -q -F - <<'EOF'\nwip: half done\nEOF"

        self.assertNotEqual(problems(command, []), [])

    def test_an_unreadable_substitution_is_left_to_the_push_check(self):
        self.assertEqual(problems('git commit -m "$(git log -1 --format=%B)"', []), [])

    def test_a_message_file_is_checked(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "msg"
            path.write_text(NUMBER)

            self.assertNotEqual(problems(f"git commit -F {path}", []), [])
            self.assertNotEqual(problems(f"git commit --file={path}", []), [])

    def test_committed_decides_when_installed(self):
        found = problems("git commit -m 'feat: x'", [], committed=lambda m: "said no")

        self.assertEqual(found, ["commit message: said no"])


class WithCommitted(unittest.TestCase):
    def test_committed_decides_when_installed(self):
        verdicts = {GOOD: None, "feat: added a thing\n": "subject should be imperative"}

        found = problems(
            "git push", [GOOD, "feat: added a thing\n"], committed=lambda m: verdicts[m]
        )

        self.assertEqual(len(found), 1)
        self.assertIn("imperative", found[0])


class UnpushedCommitsInARealRepository(unittest.TestCase):
    """CI checks commits with --no-merges, and stacked branches are updated by merging the
    base in, so a merge commit is not checked before a push either."""

    def git(self, repo, *args):
        subprocess.run(["git", "-C", str(repo), *args], check=True, capture_output=True)

    def test_merge_commits_are_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            remote, repo = Path(tmp) / "remote.git", Path(tmp) / "repo"
            subprocess.run(["git", "init", "-q", "--bare", "-b", "main", str(remote)], check=True)
            subprocess.run(["git", "clone", "-q", str(remote), str(repo)], check=True,
                           capture_output=True)
            for key, value in [("user.name", "Test"), ("user.email", "test@example.invalid")]:
                self.git(repo, "config", key, value)
            self.git(repo, "commit", "-q", "--allow-empty", "-m", "chore: start")
            self.git(repo, "push", "-q", "origin", "HEAD:main")
            self.git(repo, "checkout", "-q", "-b", "chore/base")
            self.git(repo, "commit", "-q", "--allow-empty", "-m", "chore: base work")
            self.git(repo, "checkout", "-q", "-b", "feature/top", "main")
            self.git(repo, "commit", "-q", "--allow-empty", "-m", "feat: top work")
            self.git(repo, "merge", "-q", "--no-ff", "--no-edit", "chore/base")

            subjects = [m.splitlines()[0] for _, m in guard.unpushed_commits(repo)]

            self.assertEqual(sorted(subjects), ["chore: base work", "feat: top work"])


if __name__ == "__main__":
    unittest.main()
