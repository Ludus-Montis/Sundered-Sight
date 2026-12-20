"""Spec 0005 R8: release notes are rendered from git-cliff's Markdown subset, in one pass,
with everything else escaped.

Run: python3 -m unittest discover -s tools/site -p 'test_*.py'
"""

import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("notes", Path(__file__).with_name("notes.py"))
notes = importlib.util.module_from_spec(spec)
spec.loader.exec_module(notes)

REPO = "https://github.com/o/r"


def item(text, repo=REPO):
    return notes.render(f"- {text}", repo)


class NotesTest(unittest.TestCase):
    def test_code_is_left_as_written(self):
        self.assertEqual(item("Use `see (#5) **here**`"),
                         "<ul><li>Use <code>see (#5) **here**</code></li></ul>")

    def test_bold_does_not_span_code(self):
        self.assertEqual(item("**a `b** c`"),
                         "<ul><li>**a <code>b** c</code></li></ul>")

    def test_bold_and_pull_requests_still_render(self):
        self.assertEqual(item("**sim:** Add `Terrain` (#4)"),
                         f'<ul><li><strong>sim:</strong> Add <code>Terrain</code> '
                         f'(<a href="{REPO}/pull/4">#4</a>)</li></ul>')

    def test_the_repository_address_is_escaped(self):
        html = item("Fix (#7)", repo='https://x/"><script>')
        self.assertIn('href="https://x/&quot;&gt;&lt;script&gt;/pull/7"', html)
        self.assertNotIn("<script>", html)


if __name__ == "__main__":
    unittest.main()
