"""Tests for changed_areas.py: which CI areas a set of changed paths needs.

Run: python3 -m unittest discover -s ci
"""

import importlib.util
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("changed_areas", Path(__file__).with_name("changed_areas.py"))
changed_areas = importlib.util.module_from_spec(spec)
spec.loader.exec_module(changed_areas)


def areas(*paths, root=ROOT):
    return changed_areas.areas_for(list(paths), root)


class OwnFiles(unittest.TestCase):
    def test_a_sim_change_also_needs_the_crates_that_use_it(self):
        self.assertEqual(
            areas("crates/game-sim/src/lib.rs"), {"sim", "senses", "host", "game", "app"}
        )

    def test_both_changed_needs_both(self):
        self.assertEqual(
            areas("crates/game-sim/tests/spatial.rs", "frontends/bevy-client/Cargo.toml"),
            {"sim", "senses", "host", "game", "client", "app"},
        )

    def test_a_quantities_change_needs_quantities(self):
        self.assertIn("quantities", areas("crates/quantities/src/lib.rs"))

    def test_an_observation_change_needs_observation(self):
        self.assertIn("observation", areas("crates/observation/src/lib.rs"))

    def test_a_form_change_needs_everything_that_carries_a_form(self):
        self.assertEqual(
            areas("crates/form/src/lib.rs"),
            {"form", "anatomy", "body-file", "sim", "cases", "surface", "observation", "senses", "view", "perception", "api",
             "host", "game", "client", "app"},
        )

    def test_a_sense_kind_change_needs_everything_that_names_a_sense(self):
        # The simulation and every crate that carries a form (Decision 0169-6).
        self.assertEqual(
            areas("crates/sense-kind/src/lib.rs"),
            {"sense-kind", "sim", "form", "anatomy", "body-file", "cases", "surface", "observation", "senses", "view",
             "perception", "api", "host", "game", "client", "app"},
        )

    def test_a_view_change_needs_everything_that_shows_the_view(self):
        self.assertEqual(
            areas("crates/view/src/lib.rs"),
            {"view", "perception", "api", "host", "game", "client", "app"},
        )

    def test_a_client_change_needs_the_client_and_the_binary(self):
        self.assertEqual(areas("frontends/bevy-client/src/lib.rs"), {"client", "app"})

    def test_a_game_change_needs_the_game_and_the_binary(self):
        self.assertEqual(areas("apps/game/src/lib.rs"), {"game", "app"})

    def test_content_is_a_game_change(self):
        # Spec 0130 (3b.1) R6: game's and the binary's tests load content/ (Decision 0109-1).
        self.assertEqual(areas("content/room.json5"), {"game", "app"})

    def test_a_binary_change_needs_only_the_binary(self):
        self.assertEqual(areas("apps/sundered-sight/src/main.rs"), {"app"})

    def test_a_similar_prefix_is_not_the_area(self):
        self.assertEqual(areas("crates/game-sim-extra/src/lib.rs"), set())


class SharedInputs(unittest.TestCase):
    def test_shared_build_inputs_need_every_area(self):
        for path in ["Cargo.toml", "Cargo.lock", "clippy.toml", "rust-toolchain.toml",
                     ".cargo/config.toml", ".github/workflows/ci.yml"]:
            with self.subTest(path=path):
                self.assertEqual(areas(path), {"sim", "quantities", "sense-kind", "form", "anatomy", "body-file", "cases", "surface", "observation", "senses",
                                               "view", "perception", "api", "host", "game",
                                               "client", "app"})


class NoRustBuild(unittest.TestCase):
    def test_docs_tooling_and_the_fyrox_workspace_need_no_area(self):
        for path in ["specs/0001-spatial-primitives.md", "CLAUDE.md", "ci/pr_lint.py",
                     ".claude/hooks/stop_lint.py", "engines/fyrox-spike/game/src/lib.rs",
                     ".github/workflows/pr-lint.yml"]:
            with self.subTest(path=path):
                self.assertEqual(areas(path), set())


class PathDependencies(unittest.TestCase):
    def test_an_area_is_rebuilt_when_a_crate_it_depends_on_changes(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "crates/game-sim").mkdir(parents=True)
            (root / "crates/game-sim/Cargo.toml").write_text('[package]\nname = "game-sim"\n')
            (root / "frontends/bevy-client").mkdir(parents=True)
            (root / "frontends/bevy-client/Cargo.toml").write_text(
                '[package]\nname = "bevy-client"\n\n'
                '[dependencies]\ngame-sim = { path = "../../crates/game-sim" }\n'
            )

            self.assertEqual(areas("crates/game-sim/src/lib.rs", root=root), {"sim", "client"})


class EveryMemberHasAnArea(unittest.TestCase):
    def test_each_root_workspace_member_is_an_area(self):
        members = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["members"]

        self.assertEqual(sorted(members), sorted(changed_areas.AREAS.values()))


if __name__ == "__main__":
    unittest.main()
