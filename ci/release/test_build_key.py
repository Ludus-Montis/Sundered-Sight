"""Tests for build_key.py: a playable binary's key changes exactly when its build inputs do.

Run: python3 -m unittest discover -s ci/release
"""

import importlib.util
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
spec = importlib.util.spec_from_file_location("build_key", Path(__file__).with_name("build_key.py"))
build_key = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build_key)

GAME_MANIFEST = '[package]\nname = "sundered-sight"\n'
GAME_WITH_SIM = GAME_MANIFEST + '\n[dependencies]\ngame-sim = { path = "../../crates/game-sim" }\n'


class Repository:
    """A throwaway git repository shaped like this one."""

    def __init__(self, test, game_manifest=GAME_MANIFEST):
        tmp = tempfile.TemporaryDirectory()
        test.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "Test")
        self.git("config", "user.email", "test@example.invalid")
        self.write("Cargo.toml", '[workspace]\nmembers = ["crates/game-sim", "apps/sundered-sight"]\n')
        self.write("Cargo.lock", "# lock v1\n")
        self.write("rust-toolchain.toml", '[toolchain]\nchannel = "1.97.1"\n')
        self.write("clippy.toml", "")
        self.write("apps/sundered-sight/Cargo.toml", game_manifest)
        self.write("apps/sundered-sight/src/main.rs", "fn main() {}\n")
        self.write("crates/game-sim/Cargo.toml", '[package]\nname = "game-sim"\n')
        self.write("crates/game-sim/src/lib.rs", "")
        self.write("docs/notes.md", "notes\n")
        self.write("ci/release/package.py", "# packaging\n")

    def git(self, *args):
        return subprocess.run(["git", "-C", str(self.root), *args], check=True,
                              capture_output=True, text=True).stdout.strip()

    def write(self, path, text):
        (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        (self.root / path).write_text(text)

    def commit(self, **changes):
        for path, text in changes.items():
            self.write(path.replace("__", "/"), text)
        self.git("add", "-A")
        self.git("commit", "-q", "--allow-empty", "-m", "chore: change")
        return self.git("rev-parse", "HEAD")

    def key(self, commit="HEAD", platform="linux-x86_64"):
        return build_key.key(self.root, commit, platform)


class SameInputsSameKey(unittest.TestCase):
    def test_a_commit_keys_the_same_every_time(self):
        repo = Repository(self)
        repo.commit()

        self.assertEqual(repo.key(), repo.key())

    def test_each_platform_has_its_own_key(self):
        repo = Repository(self)
        repo.commit()

        self.assertNotEqual(repo.key(platform="linux-x86_64"),
                            repo.key(platform="windows-x86_64"))

    def test_the_key_names_the_game_and_platform(self):
        repo = Repository(self)
        repo.commit()

        self.assertRegex(repo.key(platform="windows-x86_64"),
                         r"^sundered-sight-windows-x86_64-[0-9a-f]{16}$")


class WhatChangesTheKey(unittest.TestCase):
    def assert_changes_key(self, expected, **changes):
        repo = Repository(self)
        before = repo.commit()
        after = repo.commit(**changes)

        self.assertEqual(repo.key(before) != repo.key(after), expected, changes)

    def test_game_code_changes_it(self):
        self.assert_changes_key(True, **{"apps__sundered-sight__src__main.rs": "fn main() { }\n"})

    def test_shared_build_inputs_change_it(self):
        self.assert_changes_key(True, **{"Cargo.lock": "# lock v2\n"})
        self.assert_changes_key(True, **{"Cargo.toml": "[workspace]\nmembers = []\n"})
        self.assert_changes_key(True, **{"rust-toolchain.toml": "[toolchain]\nchannel = \"2\"\n"})

    def test_docs_tooling_lints_and_unused_crates_do_not(self):
        self.assert_changes_key(False, **{"docs__notes.md": "more notes\n"})
        self.assert_changes_key(False, **{"ci__release__package.py": "# new packaging\n"})
        self.assert_changes_key(False, **{"clippy.toml": "too-many-lines-threshold = 10\n"})
        self.assert_changes_key(False, **{"crates__game-sim__src__lib.rs": "pub fn a() {}\n"})

    def test_content_is_not_a_build_input(self):
        # Spec 0130 (3b.1) R6: content is read at start, so the binary is re-packaged.
        self.assert_changes_key(False, **{"content__room.json5": "{ fills: [] }\n"})

    def test_a_crate_the_game_depends_on_changes_it(self):
        repo = Repository(self, game_manifest=GAME_WITH_SIM)
        before = repo.commit()
        after = repo.commit(**{"crates__game-sim__src__lib.rs": "pub fn a() {}\n"})

        self.assertNotEqual(repo.key(before), repo.key(after))


class ThisRepository(unittest.TestCase):
    def test_inputs_are_the_game_and_the_shared_build_files(self):
        inputs = build_key.inputs(ROOT)

        for path in ["apps/sundered-sight", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
            with self.subTest(path=path):
                self.assertIn(path, inputs)
        self.assertNotIn("clippy.toml", inputs)

    def test_the_release_workflow_builds_with_the_keyed_command(self):
        workflow = (ROOT / ".github/workflows/release.yml").read_text()

        self.assertIn(f"run: {build_key.BUILD_COMMAND}\n", workflow)

    def test_the_release_plan_builds_the_zips_when_content_changes(self):
        # Spec 0130 (3b.1) R6: a content change is a game change, so its PR builds the zips.
        workflow = (ROOT / ".github/workflows/release.yml").read_text()
        plan = workflow[workflow.index("changed() {"):workflow.index("if [ \"$GITHUB_EVENT_NAME\"")]

        self.assertRegex(plan, r"git diff --quiet[^\n]*\n?[^\n]*\bcontent\b")


if __name__ == "__main__":
    unittest.main()
