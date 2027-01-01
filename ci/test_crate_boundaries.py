"""Tests for crate_boundaries.py: each workspace crate depends only on the crates it may.

Run: python3 -m unittest discover -s ci
"""

import importlib.util
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location(
    "crate_boundaries", Path(__file__).with_name("crate_boundaries.py"))
crate_boundaries = importlib.util.module_from_spec(spec)
spec.loader.exec_module(crate_boundaries)


class Workspace:
    """A throwaway workspace with crates under crates/<name>."""

    def __init__(self, root):
        self.root = Path(root)
        self.members = []

    def crate(self, name, depends_on=(), dev_depends_on=()):
        folder = self.root / "crates" / name
        folder.mkdir(parents=True)
        lines = [f'[package]\nname = "{name}"\n', "[dependencies]"]
        lines += [f'{dep} = {{ path = "../{dep}" }}' for dep in depends_on]
        lines += ["", "[dev-dependencies]", 'serde_json = "1"']
        lines += [f'{dep} = {{ path = "../{dep}" }}' for dep in dev_depends_on]
        (folder / "Cargo.toml").write_text("\n".join(lines) + "\n")
        self.members.append(f"crates/{name}")
        members = ", ".join(f'"{member}"' for member in self.members)
        (self.root / "Cargo.toml").write_text(f"[workspace]\nmembers = [{members}]\n")
        return self


def problems(workspace, allowed):
    return crate_boundaries.problems(workspace.root, allowed)


class Boundaries(unittest.TestCase):
    def test_an_allowed_dependency_passes(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("units").crate("sim", ["units"])

            self.assertEqual(problems(workspace, {"units": set(), "sim": {"units"}}), [])

    def test_a_dependency_not_on_the_list_fails_naming_both_crates(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("sim").crate("client", ["sim"])

            found = problems(workspace, {"sim": set(), "client": set()})

            self.assertEqual(len(found), 1)
            self.assertIn("client", found[0])
            self.assertIn("sim", found[0])

    def test_a_dev_dependency_is_held_to_the_list_too(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("sim").crate("client", dev_depends_on=["sim"])

            self.assertEqual(len(problems(workspace, {"sim": set(), "client": set()})), 1)

    def test_a_dev_only_crate_may_not_be_a_normal_dependency(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("cases").crate("mesher", ["cases"])

            found = crate_boundaries.problems(
                workspace.root, {"cases": set(), "mesher": {"cases"}}, {"cases"})

            self.assertEqual(found, ["mesher may use cases only as a dev-dependency"])

    def test_a_dev_only_crate_may_be_a_dev_dependency(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("cases").crate("mesher", dev_depends_on=["cases"])

            found = crate_boundaries.problems(
                workspace.root, {"cases": set(), "mesher": {"cases"}}, {"cases"})

            self.assertEqual(found, [])

    def test_a_crate_may_keep_another_to_its_tests(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("format").crate("sim", ["format"])

            found = crate_boundaries.problems(
                workspace.root, {"format": set(), "sim": {"format"}}, set(), {"sim": {"format"}})

            self.assertEqual(found, ["sim may use format only as a dev-dependency"])

    def test_a_crate_kept_to_anothers_tests_is_free_elsewhere(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = (Workspace(tmp).crate("format").crate("sim", dev_depends_on=["format"])
                         .crate("game", ["format"]))

            found = crate_boundaries.problems(
                workspace.root, {"format": set(), "sim": {"format"}, "game": {"format"}},
                set(), {"sim": {"format"}})

            self.assertEqual(found, [])

    def test_an_unlisted_crate_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("units").crate("newcomer")

            found = problems(workspace, {"units": set()})

            self.assertEqual(len(found), 1)
            self.assertIn("newcomer", found[0])

    def test_dependencies_outside_the_workspace_are_not_checked(self):
        with tempfile.TemporaryDirectory() as tmp:
            workspace = Workspace(tmp).crate("units")

            self.assertEqual(problems(workspace, {"units": set()}), [])

    def test_main_reports_problems_and_exits_non_zero(self):
        with tempfile.TemporaryDirectory() as tmp:
            Workspace(tmp).crate("newcomer")

            self.assertEqual(crate_boundaries.main([tmp]), 1)


class ThisRepository(unittest.TestCase):
    def test_the_repositorys_crates_keep_to_their_boundaries(self):
        self.assertEqual(crate_boundaries.problems(ROOT, crate_boundaries.ALLOWED), [])


if __name__ == "__main__":
    unittest.main()
