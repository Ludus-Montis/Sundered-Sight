#!/usr/bin/env python3
"""The showcase site (spec 0005 R6, spec 0006 R8): one static page listing the game's
versions, newest first, each with its stills and clips.

Usage: build.py <releases.json> <showcase-dir> <out-dir>
  releases.json   the repository's releases, as `GET /repos/{owner}/{repo}/releases` gives
  showcase-dir    `<tag>.json` per release: the release's `showcase.json` asset, the
                  capture's report (ci/showcase/capture.py)
  out-dir         gets `index.html`

`main`'s latest capture (R7, Decision 0042) is the `showcase-main` pre-release: it is shown
above the versions, never listed as one.

The data is fetched by `.github/workflows/site-pages.yml` at build time and never
committed. Versions are the published `vMAJOR.MINOR.PATCH` releases (Decision 0004).
"""

import json
import re
import sys
from html import escape
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import notes  # noqa: E402  (beside this file)

VERSION_TAG = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")
MAIN_TAG = "showcase-main"
SPEC = "https://github.com/Ludus-Montis/Sundered-Sight/blob/main/specs/0005-showcase.md"

STYLE = """
:root { --bg: #fbfaf7; --fg: #1d1d1b; --muted: #6b6a64; --line: #dedbd2; --accent: #8a4b14; }
@media (prefers-color-scheme: dark) {
  :root { --bg: #161614; --fg: #e9e7e0; --muted: #a09d94; --line: #34332f; --accent: #e0a464; }
}
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--fg);
  font: 16px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }
a { color: var(--accent); }
main { max-width: 72rem; margin: 0 auto; padding: 1rem; }
h2 { margin-top: 2rem; border-bottom: 1px solid var(--line); }
.when, .empty { color: var(--muted); }
.notes h4 { margin: 0.5rem 0 0.25rem; }
.notes ul { margin: 0 0 0.5rem; }
.stills { display: grid; grid-template-columns: repeat(auto-fill, minmax(18rem, 1fr));
  gap: 0.5rem; }
.stills figure { margin: 0; }
.stills img { width: 100%; height: auto; border: 1px solid var(--line); }
.stills figcaption { font-size: 0.85rem; color: var(--muted); }
.clip video { width: 100%; max-width: 64rem; height: auto; border: 1px solid var(--line); }
"""


def _scenarios(release, report):
    """The captured scenarios of `report` whose stills `release` has, with their URLs, and
    their clip's URL when the release has it (else None)."""
    urls = {asset["name"]: asset["browser_download_url"] for asset in release["assets"]}
    shown = []
    for made in (report or {}).get("scenarios", []):
        stills = [{"name": still["name"], "url": urls[still["file"]]}
                  for still in made.get("stills", []) if still["file"] in urls]
        if made.get("status") == "captured" and stills:
            shown.append({"title": made["title"], "stills": stills,
                          "clip": urls.get(made.get("clip") or "")})
    return shown


def _repository(release):
    """The repository's address, from a release's page address."""
    return release["html_url"].split("/releases/", 1)[0]


def versions(releases, showcases):
    """The published versions, newest first; `showcases` maps a tag to its report."""
    listed = []
    for release in releases:
        match = VERSION_TAG.match(release["tag_name"])
        if not match or release["draft"] or release["prerelease"]:
            continue
        listed.append((tuple(int(part) for part in match.groups()), {
            "version": ".".join(match.groups()),
            "url": release["html_url"],
            "date": (release.get("published_at") or "")[:10],
            "notes": notes.render(release.get("body"), _repository(release)),
            "scenarios": _scenarios(release, showcases.get(release["tag_name"])),
        }))
    return [version for _, version in sorted(listed, key=lambda pair: pair[0], reverse=True)]


def latest(releases, showcases):
    """`main`'s latest capture, or None when there is none."""
    release = next((r for r in releases if r["tag_name"] == MAIN_TAG), None)
    if release is None or MAIN_TAG not in showcases:
        return None
    updated = max((asset.get("updated_at") or "" for asset in release["assets"]), default="")
    return {
        "name": release.get("name") or MAIN_TAG,
        "url": release["html_url"],
        "date": updated[:10],
        "scenarios": _scenarios(release, showcases[MAIN_TAG]),
    }


def _clip(scenario):
    """The scenario's clip, played in the page with its first still as the poster."""
    clip, poster = escape(scenario["clip"]), escape(scenario["stills"][0]["url"])
    return (f'<div class="clip"><video controls preload="none" poster="{poster}" '
            f'src="{clip}"></video><p><a href="{clip}">Download the clip</a></p></div>')


def _scenario_stills(scenarios):
    lines = []
    for scenario in scenarios:
        lines.append(f"<h3>{escape(scenario['title'])}</h3>")
        if scenario.get("clip"):
            lines.append(_clip(scenario))
        figures = "".join(
            f'<figure><a href="{escape(still["url"])}"><img src="{escape(still["url"])}" '
            f'alt="{escape(still["name"])}" loading="lazy"></a>'
            f'<figcaption>{escape(still["name"])}</figcaption></figure>'
            for still in scenario["stills"])
        lines.append(f'<div class="stills">{figures}</div>')
    return lines


def _version(version):
    lines = [f'<h2><a href="{escape(version["url"])}">{escape(version["version"])}</a></h2>',
             f'<p class="when">{escape(version["date"])}</p>']
    if version["notes"]:
        lines.append(f'<div class="notes">{version["notes"]}</div>')
    if not version["scenarios"]:
        lines.append('<p class="empty">No stills for this version.</p>')
    return "\n".join(lines + _scenario_stills(version["scenarios"]))


def _latest(capture):
    lines = ["<h2>Latest on main</h2>",
             f'<p class="when"><a href="{escape(capture["url"])}">{escape(capture["name"])}</a>'
             f' · {escape(capture["date"])}</p>']
    return "\n".join(lines + _scenario_stills(capture["scenarios"]))


def page(listed, capture=None):
    """The whole page: `main`'s latest `capture`, if any, then the versions `listed`."""
    body = "\n".join(_version(version) for version in listed) or \
        '<p class="empty">No versions yet.</p>'
    if capture is not None:
        body = _latest(capture) + "\n" + body
    return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Sundered-Sight showcase</title>
<style>{STYLE}</style>
</head>
<body>
<main>
<h1>Sundered-Sight</h1>
<p>The game as it is on main, then each version, newest first, with stills and clips of
the playable spike taken in CI (<a href="{SPEC}">spec 0005</a>). Downloads are on each
version's release page.</p>
{body}
</main>
</body>
</html>
"""


def main(argv):
    if len(argv) != 4:
        print(__doc__, file=sys.stderr)
        return 2
    _, releases_path, showcase_dir, out_dir = argv
    releases = json.loads(Path(releases_path).read_text(encoding="utf-8"))
    showcases = {path.stem: json.loads(path.read_text(encoding="utf-8"))
                 for path in sorted(Path(showcase_dir).glob("*.json"))}
    out = Path(out_dir)
    out.mkdir(parents=True, exist_ok=True)
    html = page(versions(releases, showcases), latest(releases, showcases))
    (out / "index.html").write_text(html, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
