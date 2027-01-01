"""Tests for package.py: the playable zip a release attaches. Run: python3 -m unittest discover -s ci/release"""

import importlib.util
import tempfile
import unittest
import zipfile
from pathlib import Path

spec = importlib.util.spec_from_file_location("package", Path(__file__).with_name("package.py"))
package = importlib.util.module_from_spec(spec)
spec.loader.exec_module(package)


class Package(unittest.TestCase):
    def build(self, binary_name, platform):
        tmp = Path(self.enterContext(tempfile.TemporaryDirectory()))
        binary = tmp / binary_name
        binary.write_bytes(b"\x7fELF pretend game")
        content = tmp / "content"
        content.mkdir()
        (content / "materials.json5").write_text("{ materials: {} }\n")
        (content / "room.json5").write_text("{ fills: [] }\n")
        return package.package(
            binary, "0.2.0", platform, "abc1234", tmp / "out", content, branch="fix/air-corners"
        )

    def test_the_zip_is_named_by_game_version_and_platform(self):
        archive = self.build("sundered-sight", "linux-x86_64")

        self.assertEqual(archive.name, "sundered-sight-0.2.0-linux-x86_64.zip")

    def test_it_holds_the_game_a_readme_and_the_content_in_one_folder(self):
        archive = self.build("sundered-sight.exe", "windows-x86_64")

        with zipfile.ZipFile(archive) as contents:
            self.assertEqual(
                sorted(contents.namelist()),
                [
                    "sundered-sight-0.2.0-windows-x86_64/BUILD.txt",
                    "sundered-sight-0.2.0-windows-x86_64/README.txt",
                    "sundered-sight-0.2.0-windows-x86_64/content/materials.json5",
                    "sundered-sight-0.2.0-windows-x86_64/content/room.json5",
                    "sundered-sight-0.2.0-windows-x86_64/sundered-sight.exe",
                ],
            )

    def test_the_zip_holds_the_content(self):
        # Spec 0130 (3b.1) R6: the game reads content/ beside itself (Decision 0109-1).
        archive = self.build("sundered-sight", "linux-x86_64")

        with zipfile.ZipFile(archive) as contents:
            room = contents.read("sundered-sight-0.2.0-linux-x86_64/content/room.json5")
        self.assertEqual(room.decode(), "{ fills: [] }\n")

    def test_it_packages_the_content_in_this_repository_by_default(self):
        self.assertEqual(package.CONTENT, Path(__file__).resolve().parents[2] / "content")

    def test_the_readme_says_what_was_built_and_how_to_play(self):
        archive = self.build("sundered-sight", "linux-x86_64")

        with zipfile.ZipFile(archive) as contents:
            readme = contents.read("sundered-sight-0.2.0-linux-x86_64/README.txt").decode()
        for expected in ["0.2.0", "abc1234", "linux-x86_64", "./sundered-sight"]:
            with self.subTest(expected=expected):
                self.assertIn(expected, readme)

    def test_a_build_file_names_the_version_and_branch_for_the_game_to_show(self):
        # Spec 0184, 4.1 R13: the development line shows which build is being played.
        archive = self.build("sundered-sight", "linux-x86_64")

        with zipfile.ZipFile(archive) as contents:
            build = contents.read("sundered-sight-0.2.0-linux-x86_64/BUILD.txt").decode()
        self.assertEqual(build, "0.2.0 fix/air-corners\n")

    def test_the_game_stays_executable_on_linux(self):
        archive = self.build("sundered-sight", "linux-x86_64")

        with zipfile.ZipFile(archive) as contents:
            info = contents.getinfo("sundered-sight-0.2.0-linux-x86_64/sundered-sight")
        self.assertTrue((info.external_attr >> 16) & 0o111)


if __name__ == "__main__":
    unittest.main()
