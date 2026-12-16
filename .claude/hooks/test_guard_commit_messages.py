"""Tests for guard_commit_messages.py, with git and committed stubbed."""

import importlib.util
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


def problems(command, messages, committed=None):
    """Problems the guard finds for `command`, given the unpushed commits' messages."""
    return guard.problems_for(
        command,
        unpushed=lambda: [(f"sha{i}", m) for i, m in enumerate(messages)],
        committed=committed,
    )


class OnlyPushesAreChecked(unittest.TestCase):
    def test_commands_other_than_push_pass_even_with_bad_commits(self):
        for command in ["git status", "git commit -m 'wip: x'", "echo git push", "git log"]:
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


class WithCommitted(unittest.TestCase):
    def test_committed_decides_when_installed(self):
        verdicts = {GOOD: None, "feat: added a thing\n": "subject should be imperative"}

        found = problems(
            "git push", [GOOD, "feat: added a thing\n"], committed=lambda m: verdicts[m]
        )

        self.assertEqual(len(found), 1)
        self.assertIn("imperative", found[0])


if __name__ == "__main__":
    unittest.main()
