"""The PR comment for mutation testing in CI (Decision 0008).

`mutants_report.py <mutants.out dir> <cargo-mutants exit code>` prints one sticky comment
body (MARKER first): the count of each outcome, then each mutant no test caught as
`path:line: change`, cut to fit one comment. It always exits 0: missed mutants are
advisory, and a person judges each.

cargo-mutants documents no file in mutants.out as a stable format, so this reads only the
plain lists (`caught.txt`, `missed.txt`, `timeout.txt`, `unviable.txt`, one mutant per
line as `path:line:column: change`) and the exit code. A missing list counts as empty:
a diff with nothing to mutate may leave no output at all.
"""

import re
import sys
from pathlib import Path

MARKER = "<!-- mutants -->"
HEADING = "## Mutation testing"
OUTCOMES = ("caught", "missed", "timeout", "unviable")
# cargo-mutants' exit codes: 0 all caught, 2 some missed, 3 some timed out, 4 the tests
# already failed before any mutation.
TESTED = {0, 2, 3}
BASELINE_FAILED = 4
LOCATION = re.compile(r"^(?P<path>[^:]+):(?P<line>\d+)(?::\d+)?: (?P<change>.+)$")
# GitHub's comment limit is 65536 characters; keep a margin.
COMMENT_LIMIT = 60_000


def read_outcomes(out_dir):
    """Each outcome's mutant lines; a missing list is empty."""
    outcomes = {}
    for name in OUTCOMES:
        path = Path(out_dir) / f"{name}.txt"
        text = path.read_text() if path.is_file() else ""
        outcomes[name] = [line for line in text.splitlines() if line.strip()]
    return outcomes


def short_location(line):
    """`path:line:column: change` as `path:line: change`."""
    match = LOCATION.match(line)
    return f"{match['path']}:{match['line']}: {match['change']}" if match else line


def counts_line(outcomes):
    return " · ".join(f"{len(outcomes[name])} {name}" for name in OUTCOMES)


def unchecked_list(lines, room):
    """Bullets for the lines that fit in `room` characters, then a note of the rest."""
    bullets = []
    for index, line in enumerate(lines):
        bullet = f"- `{short_location(line)}`"
        note = f"- _…and {len(lines) - index} more not shown; see the run's mutants.out artifact._"
        if sum(len(b) + 1 for b in bullets) + len(bullet) + len(note) + 2 > room:
            return bullets + [note]
        bullets.append(bullet)
    return bullets


def findings(outcomes):
    """The comment's body after its counts."""
    unchecked = outcomes["missed"] + outcomes["timeout"]
    if unchecked:
        intro = (
            "No test noticed these changes (missed or timed out). Advisory: answer each "
            "with a test, or a note that it is equivalent."
        )
        return [intro, ""] + unchecked_list(unchecked, COMMENT_LIMIT - 1_000)
    tested = len(outcomes["caught"])
    if tested:
        return [f"All {tested} mutants were caught: every change made a test fail."]
    return ["Nothing to mutate in the changed `game-sim` code."]


def comment_body(outcomes, exit_code):
    lines = [MARKER, HEADING, ""]
    if exit_code == BASELINE_FAILED:
        return "\n".join(lines + ["The tests already failed before any mutation, so none was tested."])
    if exit_code not in TESTED:
        return "\n".join(lines + [f"cargo-mutants stopped with exit code {exit_code}; see the run's log."])
    if any(outcomes.values()):
        lines += [counts_line(outcomes), ""]
    return "\n".join(lines + findings(outcomes))


def main(argv):
    if len(argv) != 2 or not argv[1].lstrip("-").isdigit():
        print("usage: mutants_report.py <mutants.out dir> <cargo-mutants exit code>", file=sys.stderr)
        return 2
    print(comment_body(read_outcomes(argv[0]), int(argv[1])))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
