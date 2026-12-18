"""Tests for mutants_report.py: a cargo-mutants run on a PR becomes one sticky, advisory
comment listing each mutant no test caught (Decision 0008).

Run: python3 -m unittest discover -s ci/mutants
"""

import io
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mutants_report

ROOT = Path(__file__).resolve().parents[2]
WORKFLOW = ROOT / ".github" / "workflows" / "mutants.yml"

MISSED = (
    "crates/game-sim/src/terrain.rs:42:9: replace <= with < in Terrain::is_solid\n"
    "crates/game-sim/src/space.rs:17:5: replace Distance::new -> Distance with Default::default()\n"
)
CAUGHT = "crates/game-sim/src/space.rs:20:5: replace + with - in add\n" * 3


def mutants_out(tmp, caught="", missed="", timeout="", unviable=""):
    """A mutants.out directory with the given outcome lists."""
    out = Path(tmp) / "mutants.out"
    out.mkdir()
    for name, text in {"caught": caught, "missed": missed, "timeout": timeout, "unviable": unviable}.items():
        (out / f"{name}.txt").write_text(text)
    return out


def run(out, exit_code):
    stdout = io.StringIO()
    with redirect_stdout(stdout):
        code = mutants_report.main([str(out), str(exit_code)])
    return code, stdout.getvalue()


class MissedMutantsTest(unittest.TestCase):
    """Given mutants no test caught, the comment lists each as path:line and its change."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        out = mutants_out(self.tmp.name, caught=CAUGHT, missed=MISSED, unviable="x.rs:1:1: y\n")
        self.code, self.body = run(out, 2)

    def test_the_comment_is_sticky(self):
        self.assertTrue(self.body.startswith(mutants_report.MARKER + "\n"))

    def test_it_counts_each_outcome(self):
        self.assertIn("3 caught", self.body)
        self.assertIn("2 missed", self.body)
        self.assertIn("0 timeout", self.body)
        self.assertIn("1 unviable", self.body)

    def test_each_missed_mutant_is_path_line_and_change(self):
        self.assertIn("crates/game-sim/src/terrain.rs:42: replace <= with < in Terrain::is_solid", self.body)
        self.assertIn(
            "crates/game-sim/src/space.rs:17: replace Distance::new -> Distance with Default::default()",
            self.body,
        )

    def test_caught_mutants_are_not_listed(self):
        self.assertNotIn("replace + with - in add", self.body)

    def test_missed_mutants_are_advisory(self):
        self.assertEqual(self.code, 0)


class PositiveOutcomeTest(unittest.TestCase):
    def test_all_caught_says_so(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, body = run(mutants_out(tmp, caught=CAUGHT), 0)
        self.assertEqual(code, 0)
        self.assertTrue(body.startswith(mutants_report.MARKER + "\n"))
        self.assertIn("All 3 mutants were caught", body)

    def test_nothing_to_mutate_when_no_mutants_were_made(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, body = run(mutants_out(tmp), 0)
        self.assertEqual(code, 0)
        self.assertIn("Nothing to mutate", body)

    def test_nothing_to_mutate_when_cargo_mutants_wrote_no_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, body = run(Path(tmp) / "mutants.out", 0)
        self.assertEqual(code, 0)
        self.assertTrue(body.startswith(mutants_report.MARKER + "\n"))
        self.assertIn("Nothing to mutate", body)


class FailedRunTest(unittest.TestCase):
    """A run that couldn't test mutants says so rather than claiming success."""

    def test_failing_baseline_tests_are_reported(self):
        with tempfile.TemporaryDirectory() as tmp:
            code, body = run(mutants_out(tmp), 4)
        self.assertEqual(code, 0)
        self.assertIn("tests already failed", body)
        self.assertNotIn("Nothing to mutate", body)

    def test_an_unexpected_exit_names_its_code(self):
        with tempfile.TemporaryDirectory() as tmp:
            _, body = run(Path(tmp) / "mutants.out", 70)
        self.assertIn("exit code 70", body)
        self.assertNotIn("Nothing to mutate", body)

    def test_timeouts_are_listed_like_missed_mutants(self):
        timeout = "crates/game-sim/src/terrain.rs:60:13: replace += with -= in step\n"
        with tempfile.TemporaryDirectory() as tmp:
            _, body = run(mutants_out(tmp, caught=CAUGHT, timeout=timeout), 3)
        self.assertIn("1 timeout", body)
        self.assertIn("crates/game-sim/src/terrain.rs:60: replace += with -= in step", body)


class CapTest(unittest.TestCase):
    def test_a_long_list_is_cut_to_fit_one_comment(self):
        line = "crates/game-sim/src/terrain.rs:{n}:9: replace {pad} with ()\n"
        missed = "".join(line.format(n=n, pad="x" * 200) for n in range(1, 1001))
        with tempfile.TemporaryDirectory() as tmp:
            _, body = run(mutants_out(tmp, missed=missed), 2)
        self.assertLessEqual(len(body), mutants_report.COMMENT_LIMIT)
        self.assertIn("1000 missed", body)
        self.assertIn("more not shown", body)


class UsageTest(unittest.TestCase):
    def test_wrong_arguments_are_a_usage_error(self):
        self.assertEqual(mutants_report.main([]), 2)
        self.assertEqual(mutants_report.main(["mutants.out", "two"]), 2)


class WorkflowTest(unittest.TestCase):
    def test_only_the_bots_own_comment_is_updated(self):
        # Anyone can post a comment starting with the marker; only ours is edited.
        lookup = next(line for line in WORKFLOW.read_text().splitlines() if "startswith" in line)
        self.assertIn('.user.login == "github-actions[bot]"', lookup)
        self.assertIn(mutants_report.MARKER, lookup)


if __name__ == "__main__":
    unittest.main()
