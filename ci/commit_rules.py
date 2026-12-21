"""Commit rules, read from committed.toml: the one place they are set.

`committed` checks commits (pre-commit and pr-lint.yml); pr_lint.py checks PR titles, which
become squash commits; guard_commit_messages.py checks an agent's commits before a push.
All three use these rules, and ci/test_commit_rules.py checks cliff.toml handles every type.
This checker covers the header's shape, type, summary and length, and the first words
`committed` is known to reject as non-imperative; `committed`, where installed, checks
the imperative mood in full.
"""

import re
import tomllib
from dataclasses import dataclass
from pathlib import Path

HEADER = re.compile(r"^(?P<type>[a-z]+)(\((?P<scope>[^()\s]+)\))?!?: (?P<summary>.*)$")

# First words of a summary that `committed` always rejects ("Subject should be in the
# imperative mood"): the BLACKLIST of its `imperative` crate (v1.0.7, wordlist_codegen.rs),
# which it consults before any stemming. A known-cases list, not an imperative check: the
# crate also rejects inflected verbs ("adds", "fixed") through a stemmer and word list that
# this does not copy, so sessions without `committed` still rely on pr-lint.yml for those.
NON_IMPERATIVE = frozenset({
    "a", "action", "always", "an", "api", "base", "basic", "business", "calculation",
    "callback", "collection", "common", "constructor", "convenience", "convenient",
    "current", "currently", "custom", "data", "deprecated", "description", "dict",
    "dictionary", "does", "dummy", "example", "factory", "false", "final", "formula",
    "function", "generic", "handler", "helper", "here", "hook", "implementation",
    "importantly", "internal", "it", "main", "method", "module", "new", "number",
    "optional", "placeholder", "reference", "result", "same", "schema", "setup", "should",
    "simple", "some", "special", "sql", "standard", "static", "string", "subclasses",
    "that", "the", "these", "this", "true", "unique", "unit", "utility", "what", "wrapper",
})
# Rewordings for the cases agents have hit; other words get the general advice.
REWORDINGS = {
    "number": "`number X` → `give X its number` or `rename X`",
}


@dataclass(frozen=True)
class Rules:
    types: tuple
    subject_length: int


def load(root):
    """The rules in `root`/committed.toml. Its allowed_types must be listed explicitly:
    committed's built-in default leaves out `ci`, `build` and `revert`."""
    config = tomllib.loads((Path(root) / "committed.toml").read_text())
    if "allowed_types" not in config:
        raise ValueError("committed.toml must list allowed_types explicitly")
    return Rules(types=tuple(config["allowed_types"]), subject_length=config["subject_length"])


def subject_problems(subject, rules):
    """Why `subject` (a commit's first line, or a PR title) breaks the rules; [] if none."""
    found = []
    match = HEADER.match(subject)
    if not match:
        found.append(f"`{subject}` is not a Conventional Commit header (`type(scope): summary`)")
    elif match["type"] not in rules.types:
        found.append(f"type `{match['type']}` is not one of {', '.join(rules.types)}")
    if match:
        summary = match["summary"]
        if not summary.strip():
            found.append(f"`{subject}` has an empty summary")
        elif summary[0].isupper():
            found.append(f"`{subject}`: the summary starts with a capital letter")
        elif summary.rstrip()[-1] in ".!?,;:":
            found.append(f"`{subject}`: the summary ends with punctuation")
        if summary.strip():
            found.extend(mood_problems(subject, summary))
    if len(subject) > rules.subject_length:
        found.append(
            f"`{subject}` is {len(subject)} characters; the limit is {rules.subject_length}"
        )
    return found


def mood_problems(subject, summary):
    """`committed`'s verdict on the summary's first word, for the words known to fail."""
    word = summary.split()[0].lower()
    if word not in NON_IMPERATIVE:
        return []
    hint = REWORDINGS.get(word, "start with a verb such as add, give, rename or update")
    return [f"`{subject}`: committed wants the imperative mood but found `{word}`; "
            f"reword it ({hint})"]
