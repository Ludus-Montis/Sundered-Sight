"""Spec 0005 R6–R8 and spec 0006 R8: the Pages site lists versions newest first, each with
its stills and clips.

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


NOTES = """## [0.4.0] - 2026-12-18

### Added

- **bevy:** Draw the terrain's top surfaces (#13)
- Use `Terrain` <directly> & more
"""


def release(tag, *assets, draft=False, prerelease=False, date="2026-12-18T22:33:43Z",
            name=None, updated="2026-12-18T22:40:00Z", body=""):
    return {
        "tag_name": tag, "name": name or tag, "body": body, "draft": draft,
        "prerelease": prerelease,
        "published_at": date, "html_url": f"https://github.com/o/r/releases/tag/{tag}",
        "assets": [{"name": asset, "browser_download_url": f"{DOWNLOAD}/{tag}/{asset}",
                    "updated_at": updated} for asset in assets],
    }


def main_capture(updated="2026-12-20T09:15:00Z"):
    """The showcase-main pre-release, holding main's latest capture."""
    return release("showcase-main", "showcase-a-room.png", "showcase.json", prerelease=True,
                   name="Showcase: main at abc1234", updated=updated)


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
            {"name": "room", "url": f"{DOWNLOAD}/v0.5.0/showcase-the-room-room.png"}],
            "clip": None}])

    def test_stills_missing_from_the_release_and_failed_scenarios_are_left_out(self):
        report = showcase(("Kept", ["showcase-a-x.png", "showcase-a-gone.png"]))
        report["scenarios"].append({"name": "b", "title": "Failed", "status": "failed",
                                    "reason": "timed out", "stills": []})
        releases = [release("v0.5.0", "showcase-a-x.png")]
        (listed,) = build.versions(releases, {"v0.5.0": report})
        self.assertEqual([s["title"] for s in listed["scenarios"]], ["Kept"])
        self.assertEqual([s["name"] for s in listed["scenarios"][0]["stills"]], ["x"])


class NotesTest(unittest.TestCase):
    def test_a_version_shows_its_release_notes(self):
        html = build.page(build.versions([release("v0.4.0", body=NOTES)], {}))
        self.assertIn("<h4>Added</h4>", html)
        self.assertIn("<li><strong>bevy:</strong> Draw the terrain&#x27;s top surfaces "
                      '(<a href="https://github.com/o/r/pull/13">#13</a>)</li>', html)
        self.assertNotIn("[0.4.0]", html)

    def test_notes_are_escaped(self):
        html = build.page(build.versions([release("v0.4.0", body=NOTES)], {}))
        self.assertIn("<li>Use <code>Terrain</code> &lt;directly&gt; &amp; more</li>", html)
        self.assertNotIn("<directly>", html)

    def test_notes_show_beside_stills_and_without_them(self):
        releases = [release("v0.5.0", "showcase-a-room.png", body=NOTES),
                    release("v0.4.0", body=NOTES)]
        showcases = {"v0.5.0": showcase(("Room", ["showcase-a-room.png"]))}
        html = build.page(build.versions(releases, showcases))
        self.assertEqual(html.count("<h4>Added</h4>"), 2)
        self.assertEqual(html.count("No stills for this version"), 1)

    def test_a_version_without_notes_shows_none(self):
        html = build.page(build.versions([release("v0.4.0")], {}))
        self.assertNotIn("<h4>", html)
        self.assertNotIn("<ul>", html)


class LatestTest(unittest.TestCase):
    def test_the_latest_main_capture_is_read_from_its_pre_release(self):
        releases = [release("v0.4.0"), main_capture()]
        showcases = {"showcase-main": showcase(("The room", ["showcase-a-room.png"]))}
        latest = build.latest(releases, showcases)
        self.assertEqual(latest["name"], "Showcase: main at abc1234")
        self.assertEqual(latest["date"], "2026-12-20")
        self.assertEqual(latest["url"], "https://github.com/o/r/releases/tag/showcase-main")
        self.assertEqual(latest["scenarios"], [{"title": "The room", "stills": [
            {"name": "room", "url": f"{DOWNLOAD}/showcase-main/showcase-a-room.png"}],
            "clip": None}])

    def test_without_a_main_capture_there_is_no_latest(self):
        self.assertIsNone(build.latest([release("v0.4.0")], {}))
        self.assertIsNone(build.latest([main_capture()], {}))

    def test_the_main_capture_is_not_listed_as_a_version(self):
        listed = build.versions([main_capture()], {"showcase-main": showcase(("R", []))})
        self.assertEqual(listed, [])


class PageTest(unittest.TestCase):
    def test_the_latest_main_capture_comes_before_the_versions(self):
        releases = [release("v0.4.0"), main_capture()]
        showcases = {"showcase-main": showcase(("The room", ["showcase-a-room.png"]))}
        html = build.page(build.versions(releases, showcases),
                          build.latest(releases, showcases))
        self.assertIn("Latest on main", html)
        self.assertLess(html.index("Latest on main"), html.index("0.4.0"))
        self.assertIn(f'src="{DOWNLOAD}/showcase-main/showcase-a-room.png"', html)
        self.assertIn("Showcase: main at abc1234", html)

    def test_without_a_main_capture_the_page_has_no_latest_section(self):
        self.assertNotIn("Latest on main", build.page([], None))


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
                [release("v0.5.0", "showcase-a-room.png"), main_capture()]), encoding="utf-8")
            (root / "showcase").mkdir()
            (root / "showcase" / "v0.5.0.json").write_text(json.dumps(
                showcase(("Room", ["showcase-a-room.png"]))), encoding="utf-8")
            code = build.main(["build.py", str(root / "releases.json"),
                               str(root / "showcase"), str(root / "site")])
            self.assertEqual(code, 0)
            (root / "showcase" / "showcase-main.json").write_text(json.dumps(
                showcase(("Room", ["showcase-a-room.png"]))), encoding="utf-8")
            code = build.main(["build.py", str(root / "releases.json"),
                               str(root / "showcase"), str(root / "site")])
            self.assertEqual(code, 0)
            html = (root / "site" / "index.html").read_text(encoding="utf-8")
            self.assertIn(f"{DOWNLOAD}/v0.5.0/showcase-a-room.png", html)
            self.assertIn(f"{DOWNLOAD}/showcase-main/showcase-a-room.png", html)


class ClipTest(unittest.TestCase):
    """Spec 0006 R8: the site plays a scenario's clip."""

    @staticmethod
    def with_clip(clip_file):
        report = showcase(("Walk", ["showcase-s0-start.png", "showcase-s0-end.png"]))
        report["scenarios"][0]["clip"] = clip_file
        return report

    def test_a_clip_plays_on_the_site(self):
        assets = ("showcase-s0-start.png", "showcase-s0-end.png", "showcase-s0.webm")
        releases = [release("v0.5.0", *assets), main_capture()]
        releases[1]["assets"] = release("showcase-main", *assets)["assets"]
        report = self.with_clip("showcase-s0.webm")
        showcases = {"v0.5.0": report, "showcase-main": report}
        listed = build.versions(releases, showcases)
        capture = build.latest(releases, showcases)
        for tag, scenarios in (("v0.5.0", listed[0]["scenarios"]),
                               ("showcase-main", capture["scenarios"])):
            self.assertEqual(scenarios[0]["clip"], f"{DOWNLOAD}/{tag}/showcase-s0.webm")
        html = build.page(listed, capture)
        for tag in ("v0.5.0", "showcase-main"):
            clip = f"{DOWNLOAD}/{tag}/showcase-s0.webm"
            poster = f"{DOWNLOAD}/{tag}/showcase-s0-start.png"
            self.assertIn(f'<video controls preload="none" poster="{poster}" src="{clip}">',
                          html)
            self.assertIn(f'<a href="{clip}"', html)

    def test_a_clip_missing_from_the_release_is_left_out(self):
        releases = [release("v0.5.0", "showcase-s0-start.png", "showcase-s0-end.png")]
        listed = build.versions(releases, {"v0.5.0": self.with_clip("showcase-s0.webm")})
        self.assertIsNone(listed[0]["scenarios"][0]["clip"])
        html = build.page(listed)
        self.assertNotIn("<video", html)
        self.assertIn(f'src="{DOWNLOAD}/v0.5.0/showcase-s0-start.png"', html)


if __name__ == "__main__":
    unittest.main()
