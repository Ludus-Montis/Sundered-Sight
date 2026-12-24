"""Tests for number_decisions.py: a PR's placeholder Decisions take its number, and so do
the references to them, but the convention's own examples keep their `NNNN`.

Run: python3 -m unittest discover -s ci
"""

import contextlib
import importlib.util
import io
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "number_decisions", Path(__file__).with_name("number_decisions.py")
)
number_decisions = importlib.util.module_from_spec(spec)
spec.loader.exec_module(number_decisions)

CONVENTION = """# Decision 0015: A Decision is numbered after the PR that adds it
A new Decision file is named `NNNN-slug.md`, where `NNNN` is the number of the PR that
adds it; a PR that adds several numbers them in parts, `NNNN-1-slug.md`, `NNNN-2-slug.md`.
No two Decisions share one (`NNNN` or `NNNN-k`).
"""

CLAUDE = """- A choice goes in `docs/decisions/`, named after its PR's number (`NNNN-k-…` for
  several in one PR).
| `docs/decisions/` | `NNNN-slug.md` numbered after the PR, or `NNNN-k-slug.md` (Decision 0015) |
"""


class Repo:
    """A throwaway checkout with the files `number_decisions` reads and writes."""

    def __init__(self, files):
        self._dir = tempfile.TemporaryDirectory()
        self.root = Path(self._dir.name)
        for path, text in files.items():
            self.write(path, text)

    def write(self, path, text):
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)

    def read(self, path):
        return (self.root / path).read_text()

    def exists(self, path):
        return (self.root / path).exists()

    def run(self, *argv):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = number_decisions.main(list(argv), root=self.root)
        return code, out.getvalue()

    def close(self):
        self._dir.cleanup()


def a_pr_with_two_decisions():
    return {
        "CLAUDE.md": CLAUDE,
        "docs/decisions/0015-decisions-numbered-by-pr.md": CONVENTION,
        "docs/decisions/NNNN-1-move-and-stop.md": "# Decision NNNN-1: Move and stop\n",
        "docs/decisions/NNNN-2-walls-block.md": (
            "# Decision NNNN-2: Walls block\nBuilds on Decision NNNN-1.\n"
        ),
        "specs/0008-walking.md": (
            "Covered by Decisions NNNN-1 and NNNN-2; see "
            "[the first](../docs/decisions/NNNN-1-move-and-stop.md).\n"
        ),
    }


class Renumbering(unittest.TestCase):
    def setUp(self):
        self.repo = Repo(a_pr_with_two_decisions())
        self.addCleanup(self.repo.close)

    def test_placeholder_files_take_the_padded_pr_number(self):
        code, _ = self.repo.run("95")
        self.assertEqual(code, 0)
        self.assertTrue(self.repo.exists("docs/decisions/0095-1-move-and-stop.md"))
        self.assertTrue(self.repo.exists("docs/decisions/0095-2-walls-block.md"))
        self.assertFalse(self.repo.exists("docs/decisions/NNNN-1-move-and-stop.md"))

    def test_references_in_a_spec_are_rewritten(self):
        self.repo.run("95")
        self.assertEqual(
            self.repo.read("specs/0008-walking.md"),
            "Covered by Decisions 0095-1 and 0095-2; see "
            "[the first](../docs/decisions/0095-1-move-and-stop.md).\n",
        )

    def test_references_in_another_decision_are_rewritten(self):
        self.repo.run("95")
        self.assertEqual(
            self.repo.read("docs/decisions/0095-2-walls-block.md"),
            "# Decision 0095-2: Walls block\nBuilds on Decision 0095-1.\n",
        )

    def test_the_conventions_examples_are_left_alone(self):
        self.repo.run("95")
        self.assertEqual(self.repo.read("docs/decisions/0015-decisions-numbered-by-pr.md"), CONVENTION)
        self.assertEqual(self.repo.read("CLAUDE.md"), CLAUDE)

    def test_it_says_what_it_changed(self):
        _, out = self.repo.run("95")
        self.assertIn("NNNN-1-move-and-stop.md -> 0095-1-move-and-stop.md", out)
        self.assertIn("specs/0008-walking.md", out)
        self.assertNotIn("CLAUDE.md", out)


class WholeDecision(unittest.TestCase):
    def test_a_single_decision_and_its_references_are_renumbered(self):
        repo = Repo({
            "CLAUDE.md": CLAUDE + "See Decision NNNN for the route.\n",
            "docs/decisions/NNNN-the-route.md": "# Decision NNNN: The route\n",
        })
        self.addCleanup(repo.close)
        repo.run("7")
        self.assertEqual(repo.read("docs/decisions/0007-the-route.md"), "# Decision 0007: The route\n")
        self.assertEqual(repo.read("CLAUDE.md"), CLAUDE + "See Decision 0007 for the route.\n")


class Refusals(unittest.TestCase):
    def test_a_clash_with_an_existing_decision_is_refused_and_nothing_changes(self):
        files = a_pr_with_two_decisions()
        files["docs/decisions/0095-1-move-and-stop.md"] = "# Decision 0095-1: Already here\n"
        repo = Repo(files)
        self.addCleanup(repo.close)
        code, out = repo.run("95")
        self.assertEqual(code, 1)
        self.assertIn("0095-1-move-and-stop.md", out)
        self.assertTrue(repo.exists("docs/decisions/NNNN-1-move-and-stop.md"))
        self.assertTrue(repo.exists("docs/decisions/NNNN-2-walls-block.md"))
        self.assertIn("NNNN-1", repo.read("specs/0008-walking.md"))

    def test_without_placeholders_nothing_changes(self):
        files = {
            "CLAUDE.md": CLAUDE,
            "docs/decisions/0015-decisions-numbered-by-pr.md": CONVENTION,
            "specs/0008-walking.md": "Mentions Decision NNNN in passing.\n",
        }
        repo = Repo(files)
        self.addCleanup(repo.close)
        code, out = repo.run("95")
        self.assertEqual(code, 0)
        self.assertIn("no placeholder", out)
        for path, text in files.items():
            self.assertEqual(repo.read(path), text)

    def test_a_pr_number_that_is_not_a_number_is_refused(self):
        repo = Repo(a_pr_with_two_decisions())
        self.addCleanup(repo.close)
        code, _ = repo.run("abc")
        self.assertEqual(code, 2)
        self.assertTrue(repo.exists("docs/decisions/NNNN-1-move-and-stop.md"))


if __name__ == "__main__":
    unittest.main()
