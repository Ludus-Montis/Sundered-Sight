"""A release's notes as HTML (spec 0005 R8): the small Markdown subset git-cliff writes
(cliff.toml), with everything else escaped.

`### Section` becomes a heading, `- item` a list item, `**bold**` and `` `code` `` their
tags, and `(#N)` a link to pull request N. The `## [version] - date` heading is left out:
the page already shows the version and its date.
"""

import re
from html import escape

# One pass, leftmost first: code is taken whole, so nothing inside it is read as bold or
# a link, and bold holds no backtick, so it never spans code (git-cliff's bold is only a
# `**scope:**` prefix).
TOKEN = re.compile(r"`(?P<code>[^`]+)`|\*\*(?P<bold>[^`]+?)\*\*|\(#(?P<pull>\d+)\)")


def _token(match, repo_url):
    if match["code"] is not None:
        return f"<code>{escape(match['code'])}</code>"
    if match["bold"] is not None:
        return f"<strong>{_inline(match['bold'], repo_url)}</strong>"
    return f'(<a href="{escape(repo_url)}/pull/{match["pull"]}">#{match["pull"]}</a>)'


def _inline(text, repo_url):
    """One line's text, escaped, with its bold, code and pull request links."""
    parts, end = [], 0
    for match in TOKEN.finditer(text):
        parts += [escape(text[end:match.start()]), _token(match, repo_url)]
        end = match.end()
    return "".join(parts + [escape(text[end:])])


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
