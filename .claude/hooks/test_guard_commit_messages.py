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
# One character over committed.toml's subject_length of 72, as in step 3a.3.
SUBJECT_73 = "docs(decisions): name what perceives and acts through a creature an actor"
assert len(SUBJECT_73) == 73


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

    def test_an_unreadable_substitution_is_blocked(self):
        found = problems('git commit -m "$(git log -1 --format=%B)"', [])

        self.assertEqual(len(found), 1)

    def test_a_message_file_is_checked(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "msg"
            path.write_text(NUMBER)

            self.assertNotEqual(problems(f"git commit -F {path}", []), [])
            self.assertNotEqual(problems(f"git commit --file={path}", []), [])

    def test_committed_decides_when_installed(self):
        found = problems("git commit -m 'feat: x'", [], committed=lambda m: "said no")

        self.assertEqual(found, ["commit message: said no"])


class AMessageFileWrittenInTheSameCall(unittest.TestCase):
    """A hook reads the command before it runs, so a -F file the same call writes is
    checked by the text being written, not by what the file held before (gap 1)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = Path(self.tmp.name) / "msg.txt"

    def tearDown(self):
        self.tmp.cleanup()

    def test_the_heredoc_written_is_checked_not_the_stale_file(self):
        self.path.write_text(GOOD)
        command = (f"cat > {self.path} <<'EOF'\n{SUBJECT_73}\n\nBody.\nEOF\n"
                   f"git add -A && git commit -F {self.path}")

        found = problems(command, [])

        self.assertEqual(len(found), 1)
        self.assertIn("73 characters", found[0])

    def test_a_good_new_message_passes_over_a_stale_bad_file(self):
        self.path.write_text(TOO_LONG)
        command = (f"cat > {self.path} <<'EOF'\nchore: tidy the hooks\nEOF\n"
                   f"git commit --file={self.path}")

        self.assertEqual(problems(command, []), [])

    def test_tee_and_a_heredoc_after_the_redirection_are_read(self):
        for write in [f"tee {self.path} <<'EOF'", f"cat <<'EOF' | tee {self.path}",
                      f"cat <<'EOF' >{self.path}"]:
            with self.subTest(write=write):
                self.path.write_text(GOOD)
                command = f"{write}\nwip: half done\nEOF\ngit commit -F {self.path}"

                self.assertNotEqual(problems(command, []), [])

    def test_an_append_adds_to_what_the_file_holds(self):
        self.path.write_text(TOO_LONG)
        command = f"echo 'Body line.' >> {self.path} && git commit -F {self.path}"

        self.assertNotEqual(problems(command, []), [])

    def test_text_that_cannot_be_known_is_blocked(self):
        for write in [f'echo "$SUBJECT" > {self.path}', f"printf '%s\\n' x > {self.path}",
                      f"git log -1 --format=%B > {self.path}",
                      f"cat <<EOF > {self.path}\nchore: $THING\nEOF\n"]:
            with self.subTest(write=write):
                self.path.write_text(GOOD)

                found = problems(f"{write} && git commit -F {self.path}", [])

                self.assertEqual(len(found), 1)
                self.assertIn("write the file in one call and commit in the next", found[0])


class AMessageInAVariable(unittest.TestCase):
    """`-m "$T"` is checked as what T holds, never as the text `$T` (gap 2)."""

    def test_an_assignment_earlier_in_the_command_is_resolved(self):
        for command in ['T="feat: add a thing"; git commit -m "$T"',
                        "T='feat: add a thing' && git commit -m \"${T}\" -m 'Body.'",
                        'export T="feat: add a thing"\ngit commit -m "$T"']:
            with self.subTest(command=command):
                self.assertEqual(problems(command, []), [])

    def test_a_bad_message_in_a_variable_is_blocked(self):
        found = problems('T="wip: half done"; git commit -m "$T"', [])

        self.assertEqual(len(found), 1)
        self.assertIn("wip", found[0])

    def test_a_single_quoted_dollar_is_literal_text(self):
        self.assertEqual(problems("git commit -m 'chore: rename $HOME in the docs'", []), [])

    def test_text_that_stays_unexpanded_is_blocked(self):
        for command in ['git commit -m "$UNSET"', 'git commit -m "chore: bump to $VERSION"',
                        'git commit -m "$(git log -1 --format=%B)"',
                        'T="chore: $(date)"; git commit -m "$T"']:
            with self.subTest(command=command):
                found = problems(command, [])

                self.assertEqual(len(found), 1)
                self.assertIn("-m with literal text or -F with a file", found[0])


class ACommitAndPushInOneCall(unittest.TestCase):
    """The push check reads commits that exist; a commit made in the same call is checked
    by its message (gap 3)."""

    def test_a_long_subject_written_committed_and_pushed_in_one_call_is_blocked(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "msg.txt"
            path.write_text(GOOD)
            command = (f"cat > {path} <<'EOF'\n{SUBJECT_73}\nEOF\n"
                       f"git add -A && git commit -F {path} && git push origin feature/session")

            found = problems(command, [])

            self.assertEqual(len(found), 1)
            self.assertIn("73 characters", found[0])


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
