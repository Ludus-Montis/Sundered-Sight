"""A release's notes as HTML (spec 0005 R8): the small Markdown subset git-cliff writes
(cliff.toml), with everything else escaped.

`### Section` becomes a heading, `- item` a list item, `**bold**` and `` `code` `` their
tags, and `(#N)` a link to pull request N. The `## [version] - date` heading is left out:
the page already shows the version and its date.
"""

import re
from html import escape

BOLD = re.compile(r"\*\*(.+?)\*\*")
CODE = re.compile(r"`([^`]+)`")
PULL = re.compile(r"\(#(\d+)\)")


def _inline(text, repo_url):
    """One line's text, escaped, with its bold, code and pull request links."""
    html = escape(text)
    html = CODE.sub(r"<code>\1</code>", html)
    html = BOLD.sub(r"<strong>\1</strong>", html)
    return PULL.sub(lambda m: f'(<a href="{repo_url}/pull/{m[1]}">#{m[1]}</a>)', html)


def render(markdown, repo_url):
    """The notes `markdown` as HTML; links to pull requests go under `repo_url`."""
    lines, items = [], []

    def close_list():
        if items:
            lines.append("<ul>" + "".join(items) + "</ul>")
            items.clear()

    for line in (markdown or "").splitlines():
        text = line.strip()
        if text.startswith(("- ", "* ")):
            items.append(f"<li>{_inline(text[2:], repo_url)}</li>")
            continue
        close_list()
        if text.startswith("### "):
            lines.append(f"<h4>{_inline(text[4:], repo_url)}</h4>")
        elif text and not text.startswith("## "):
            lines.append(f"<p>{_inline(text, repo_url)}</p>")
    close_list()
    return "\n".join(lines)
