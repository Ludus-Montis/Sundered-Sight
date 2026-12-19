"""Spec 0005 R6: the Pages site lists versions newest first, each with its stills.

Run: python3 -m unittest discover -s tools/site -p 'test_*.py'
"""

import importlib.util
import json
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("build", Path(__file__).with_name("build.py"))
build = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build)

DOWNLOAD = "https://github.com/o/r/releases/download"


def release(tag, *assets, draft=False, prerelease=False, date="2026-12-18T22:33:43Z"):
    return {
        "tag_name": tag, "draft": draft, "prerelease": prerelease, "published_at": date,
        "html_url": f"https://github.com/o/r/releases/tag/{tag}",
        "assets": [{"name": name, "browser_download_url": f"{DOWNLOAD}/{tag}/{name}"}
                   for name in assets],
    }


def showcase(*scenarios):
    """A release's showcase.json: (title, [still files]) per scenario."""
    return {"scenarios": [
        {"name": f"s{i}", "title": title, "status": "captured",
         "stills": [{"name": file.rsplit("-", 1)[-1][:-4], "file": file} for file in files]}
        for i, (title, files) in enumerate(scenarios)]}


class VersionsTest(unittest.TestCase):
    def test_versions_are_listed_newest_first(self):
        releases = [release("v0.9.0"), release("v0.10.0"), release("v0.2.1")]
        listed = build.versions(releases, {})
        self.assertEqual([v["version"] for v in listed], ["0.10.0", "0.9.0", "0.2.1"])

    def test_only_published_version_releases_are_listed(self):
        releases = [release("v0.1.0"), release("showcase-prs", prerelease=True),
                    release("v0.2.0", draft=True), release("v0.3.0-rc.1", prerelease=True),
                    release("nightly")]
        self.assertEqual([v["version"] for v in build.versions(releases, {})], ["0.1.0"])

    def test_a_version_shows_its_stills_from_its_assets(self):
        releases = [release("v0.5.0", "showcase-the-room-room.png", "showcase.json")]
        showcases = {"v0.5.0": showcase(("The room", ["showcase-the-room-room.png"]))}
        (listed,) = build.versions(releases, showcases)
        self.assertEqual(listed["date"], "2026-12-18")
        self.assertEqual(listed["url"], "https://github.com/o/r/releases/tag/v0.5.0")
        self.assertEqual(listed["scenarios"], [{"title": "The room", "stills": [
            {"name": "room", "url": f"{DOWNLOAD}/v0.5.0/showcase-the-room-room.png"}]}])

    def test_stills_missing_from_the_release_and_failed_scenarios_are_left_out(self):
        report = showcase(("Kept", ["showcase-a-x.png", "showcase-a-gone.png"]))
        report["scenarios"].append({"name": "b", "title": "Failed", "status": "failed",
                                    "reason": "timed out", "stills": []})
        releases = [release("v0.5.0", "showcase-a-x.png")]
        (listed,) = build.versions(releases, {"v0.5.0": report})
        self.assertEqual([s["title"] for s in listed["scenarios"]], ["Kept"])
        self.assertEqual([s["name"] for s in listed["scenarios"][0]["stills"]], ["x"])


class PageTest(unittest.TestCase):
    def test_the_page_shows_each_version_and_its_stills(self):
        releases = [release("v0.4.0"), release("v0.5.0", "showcase-a-room.png")]
        showcases = {"v0.5.0": showcase(("The <room>", ["showcase-a-room.png"]))}
        html = build.page(build.versions(releases, showcases))
        self.assertLess(html.index("0.5.0"), html.index("0.4.0"))
        self.assertIn(f'src="{DOWNLOAD}/v0.5.0/showcase-a-room.png"', html)
        self.assertIn("The &lt;room&gt;", html)
        self.assertNotIn("The <room>", html)
        self.assertIn("No stills for this version", html)

    def test_a_site_without_versions_says_so(self):
        self.assertIn("No versions yet", build.page([]))

    def test_main_writes_the_page_from_fetched_data(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "releases.json").write_text(json.dumps(
                [release("v0.5.0", "showcase-a-room.png")]), encoding="utf-8")
            (root / "showcase").mkdir()
            (root / "showcase" / "v0.5.0.json").write_text(json.dumps(
                showcase(("Room", ["showcase-a-room.png"]))), encoding="utf-8")
            code = build.main(["build.py", str(root / "releases.json"),
                               str(root / "showcase"), str(root / "site")])
            self.assertEqual(code, 0)
            html = (root / "site" / "index.html").read_text(encoding="utf-8")
            self.assertIn("showcase-a-room.png", html)


if __name__ == "__main__":
    unittest.main()
