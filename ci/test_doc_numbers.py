"""Tests for doc_numbers.py: a new spec or Decision is numbered after the issue that
captures it, or the PR that adds it, and no two of a kind share a number.

Run: python3 -m unittest discover -s ci
"""

import importlib.util
import json
import subprocess
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "doc_numbers", Path(__file__).with_name("doc_numbers.py")
)
doc_numbers = importlib.util.module_from_spec(spec)
spec.loader.exec_module(doc_numbers)

D = "docs/decisions/"
S = "specs/"


def problems(added, existing, pr=14, issues=(), folder=D):
    return doc_numbers.problems(
        [folder + a for a in added], [folder + e for e in existing], {pr, *issues}
    )


class Rules(unittest.TestCase):
    def test_a_decision_named_after_its_pr_passes(self):
        self.assertEqual(problems(["0014-a-choice.md"], ["0001-x.md", "0014-a-choice.md"]), [])

    def test_a_decision_with_another_number_fails(self):
        found = problems(["0010-a-choice.md"], ["0010-a-choice.md"])
        self.assertEqual(len(found), 1)
        self.assertIn("0014", found[0])

    def test_two_decisions_sharing_a_number_fail(self):
        found = problems([], ["0006-size-limits.md", "0006-the-route.md"])
        self.assertEqual(len(found), 1)
        self.assertIn("0006", found[0])

    def test_a_badly_formed_name_fails(self):
        self.assertTrue(problems(["14-a-choice.md"], ["14-a-choice.md"]))
        self.assertTrue(problems(["0014_A_Choice.md"], ["0014_A_Choice.md"]))

    def test_a_pr_with_several_decisions_numbers_each_part(self):
        added = ["0014-1-first.md", "0014-2-second.md"]
        self.assertEqual(problems(added, ["0001-x.md", *added]), [])

    def test_a_part_with_another_pr_number_fails(self):
        self.assertTrue(problems(["0010-1-a-choice.md"], ["0010-1-a-choice.md"]))

    def test_two_decisions_sharing_a_part_fail(self):
        found = problems([], ["0016-1-time.md", "0016-1-movement.md"])
        self.assertEqual(len(found), 1)
        self.assertIn("0016-1", found[0])

    def test_one_number_used_both_whole_and_in_parts_fails(self):
        found = problems([], ["0016-time.md", "0016-1-movement.md"])
        self.assertEqual(len(found), 1)
        self.assertIn("0016", found[0])

    def test_a_slug_starts_with_a_letter_so_parts_are_unambiguous(self):
        self.assertTrue(problems(["0014-2d-view.md"], ["0014-2d-view.md"]))

    def test_files_outside_the_numbered_folders_are_ignored(self):
        found = doc_numbers.problems(["docs/roadmap.md", "ci/x.md"], [D + "0001-x.md"], {14})
        self.assertEqual(found, [])


class Issues(unittest.TestCase):
    """A spec or Decision may take the number of an issue its PR names instead."""

    def test_a_decision_named_after_a_linked_issue_passes(self):
        self.assertEqual(problems(["0084-a-choice.md"], ["0084-a-choice.md"], issues=[84]), [])

    def test_a_spec_named_after_a_linked_issue_passes(self):
        added = ["0084-vision-cone.md"]
        self.assertEqual(problems(added, ["0001-x.md", *added], issues=[84], folder=S), [])

    def test_a_spec_named_after_its_pr_passes(self):
        self.assertEqual(problems(["0014-a-slice.md"], ["0014-a-slice.md"], folder=S), [])

    def test_a_spec_with_a_number_neither_issue_nor_pr_fails(self):
        found = problems(["0008-a-slice.md"], ["0008-a-slice.md"], issues=[84], folder=S)
        self.assertEqual(len(found), 1)
        self.assertIn("spec", found[0])
        self.assertIn("0014", found[0])
        self.assertIn("0084", found[0])

    def test_two_specs_sharing_a_number_fail(self):
        found = problems([], ["0006-the-split.md", "0006-showcase-clips.md"], folder=S)
        self.assertEqual(len(found), 1)
        self.assertIn("0006", found[0])

    def test_a_spec_and_a_decision_may_share_a_number(self):
        existing = [D + "0084-a-choice.md", S + "0084-vision-cone.md"]
        self.assertEqual(doc_numbers.problems(existing, existing, {84}), [])


class LinkedIssues(unittest.TestCase):
    def test_closing_and_referring_keywords_link_an_issue(self):
        body = "Closes #84. Fixes #12, resolves #7 and refs #88.\nRef #3"
        self.assertEqual(doc_numbers.linked_issues(body), {84, 12, 7, 88, 3})

    def test_a_mere_mention_links_nothing(self):
        self.assertEqual(doc_numbers.linked_issues("Like #84, see #85."), set())

    def test_keywords_are_case_insensitive(self):
        self.assertEqual(doc_numbers.linked_issues("CLOSES #84\nRefs: #85"), {84, 85})

    def test_an_empty_body_links_nothing(self):
        self.assertEqual(doc_numbers.linked_issues(None), set())


class AgainstGit(unittest.TestCase):
    """Given a PR branch, the check reads what it added from git, not from a file list."""

    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.email", "test@example.com")
        self.git("config", "user.name", "Test")
        self.write("0001-first.md")
        self.write("0006-route.md")
        self.base = self.commit("base")

    def tearDown(self):
        self.directory.cleanup()

    def git(self, *args):
        return subprocess.run(
            ["git", *args], cwd=self.root, check=True, capture_output=True, text=True
        ).stdout.strip()

    def write(self, name, folder=D):
        path = self.root / folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"# {name}\n")

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-q", "-m", message)
        return self.git("rev-parse", "HEAD")

    def run_main(self, pr, body=None):
        event = self.root / "event.json"
        head = self.git("rev-parse", "HEAD")
        event.write_text(json.dumps({"number": pr, "pull_request": {
            "base": {"sha": self.base}, "head": {"sha": head}, "body": body,
        }}))
        return doc_numbers.main([str(event)], self.root)

    def test_a_new_decision_named_after_the_pr_passes(self):
        self.write("0014-new.md")
        self.commit("add")
        self.assertEqual(self.run_main(14), 0)

    def test_a_new_decision_named_otherwise_fails(self):
        self.write("0007-new.md")
        self.commit("add")
        self.assertEqual(self.run_main(14), 1)

    def test_renaming_an_existing_decision_is_not_a_new_one(self):
        self.git("mv", f"{D}0006-route.md", f"{D}0009-route.md")
        self.commit("rename")
        self.assertEqual(self.run_main(14), 0)

    def test_a_new_spec_named_after_the_issue_the_body_closes_passes(self):
        self.write("0084-vision-cone.md", folder=S)
        self.commit("add")
        self.assertEqual(self.run_main(97, "## Issue\nCloses #84\n"), 0)

    def test_a_new_spec_named_after_an_unlinked_issue_fails(self):
        self.write("0084-vision-cone.md", folder=S)
        self.commit("add")
        self.assertEqual(self.run_main(97, "Mentions #84 only."), 1)


if __name__ == "__main__":
    unittest.main()
