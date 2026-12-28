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
        return package.package(binary, "0.2.0", platform, "abc1234", tmp / "out")

    def test_the_zip_is_named_by_game_version_and_platform(self):
        archive = self.build("sundered-sight", "linux-x86_64")

        self.assertEqual(archive.name, "sundered-sight-0.2.0-linux-x86_64.zip")

    def test_it_holds_the_game_and_a_readme_in_one_folder(self):
        archive = self.build("sundered-sight.exe", "windows-x86_64")

        with zipfile.ZipFile(archive) as contents:
            self.assertEqual(
                sorted(contents.namelist()),
                [
                    "sundered-sight-0.2.0-windows-x86_64/README.txt",
                    "sundered-sight-0.2.0-windows-x86_64/sundered-sight.exe",
                ],
            )

    def test_the_readme_says_what_was_built_and_how_to_play(self):
        archive = self.build("sundered-sight", "linux-x86_64")

        with zipfile.ZipFile(archive) as contents:
            readme = contents.read("sundered-sight-0.2.0-linux-x86_64/README.txt").decode()
        for expected in ["0.2.0", "abc1234", "linux-x86_64", "./sundered-sight"]:
            with self.subTest(expected=expected):
                self.assertIn(expected, readme)

    def test_the_game_stays_executable_on_linux(self):
        archive = self.build("sundered-sight", "linux-x86_64")

        with zipfile.ZipFile(archive) as contents:
            info = contents.getinfo("sundered-sight-0.2.0-linux-x86_64/sundered-sight")
        self.assertTrue((info.external_attr >> 16) & 0o111)


if __name__ == "__main__":
    unittest.main()
