"""Tests for size_check.py: game-sim source files over the line limit (Decision 0006).

Run: python3 -m unittest discover -s ci
"""

import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("size_check", Path(__file__).with_name("size_check.py"))
size_check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(size_check)

LIMIT = size_check.LINE_LIMIT


class LongFiles(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.root = Path(self.directory.name)

    def tearDown(self):
        self.directory.cleanup()

    def write(self, path, lines):
        file = self.root / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("//\n" * lines)

    def long_files(self):
        return size_check.long_files(self.root)

    def test_the_limit_is_300_lines(self):
        self.assertEqual(LIMIT, 300)

    def test_a_file_at_the_limit_passes(self):
        self.write("crates/game-sim/src/lib.rs", LIMIT)
        self.assertEqual(self.long_files(), [])

    def test_a_file_over_the_limit_is_reported_with_its_length(self):
        self.write("crates/game-sim/src/terrain/grid.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [("crates/game-sim/src/terrain/grid.rs", LIMIT + 1)])

    def test_long_files_are_reported_in_path_order(self):
        self.write("crates/game-sim/src/b.rs", LIMIT + 2)
        self.write("crates/game-sim/src/a.rs", LIMIT + 1)
        self.assertEqual(
            [path for path, _ in self.long_files()],
            ["crates/game-sim/src/a.rs", "crates/game-sim/src/b.rs"],
        )

    def test_acceptance_tests_are_exempt(self):
        self.write("crates/game-sim/tests/terrain.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [])

    def test_unit_test_files_are_exempt(self):
        self.write("crates/game-sim/src/terrain/grid.tests.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [])

    def test_only_rust_files_count(self):
        self.write("crates/game-sim/README.md", LIMIT + 1)
        self.assertEqual(self.long_files(), [])

    def test_every_headless_crate_is_checked(self):
        self.write("crates/quantities/src/lib.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [("crates/quantities/src/lib.rs", LIMIT + 1)])

    def test_observation_is_checked(self):
        self.write("crates/observation/src/lib.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [("crates/observation/src/lib.rs", LIMIT + 1)])

    def test_senses_is_checked(self):
        self.write("crates/senses/src/lib.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [("crates/senses/src/lib.rs", LIMIT + 1)])

    def test_the_session_crates_are_checked(self):
        for crate in ["form", "surface", "view", "perception", "api", "host"]:
            with self.subTest(crate=crate):
                path = f"crates/{crate}/src/lib.rs"
                self.write(path, LIMIT + 1)
                self.assertIn((path, LIMIT + 1), self.long_files())

    def test_the_game_is_checked(self):
        self.write("apps/game/src/lib.rs", LIMIT + 1)
        self.assertEqual(self.long_files(), [("apps/game/src/lib.rs", LIMIT + 1)])

    def test_other_crates_are_not_checked(self):
        for path in ["engines/fyrox-spike/game/src/lib.rs", "frontends/bevy-client/src/lib.rs",
                     "apps/sundered-sight/src/main.rs"]:
            self.write(path, LIMIT + 1)
        self.assertEqual(self.long_files(), [])


class Main(unittest.TestCase):
    def run_main(self, root):
        return size_check.main([str(root)])

    def test_passes_when_every_file_fits(self):
        with tempfile.TemporaryDirectory() as directory:
            self.assertEqual(self.run_main(directory), 0)

    def test_fails_when_a_file_is_too_long(self):
        with tempfile.TemporaryDirectory() as directory:
            file = Path(directory, "crates/game-sim/src/lib.rs")
            file.parent.mkdir(parents=True)
            file.write_text("//\n" * (LIMIT + 1))
            self.assertEqual(self.run_main(directory), 1)


if __name__ == "__main__":
    unittest.main()
