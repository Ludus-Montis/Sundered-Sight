"""Tests for shell_reader.py, the command reader the Bash hooks share."""

import importlib.util
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "shell_reader", Path(__file__).with_name("shell_reader.py")
)
reader = importlib.util.module_from_spec(spec)
spec.loader.exec_module(reader)


def words(command, env=None):
    return [[w.value(env) for w in c.words] for c in reader.parse(command)]


class Commands(unittest.TestCase):
    def test_separators_outside_quotes_split_commands(self):
        self.assertEqual(words("a 'b; c' && d \"e | f\"; (g) | h\ni"),
                         [["a", "b; c"], ["d", "e | f"], ["g"], ["h"], ["i"]])

    def test_a_pipe_marks_the_next_command(self):
        self.assertEqual([c.piped for c in reader.parse("a | b && c")], [False, True, False])

    def test_a_comment_is_not_a_command(self):
        self.assertEqual(words("a # b; c\nd"), [["a"], ["d"]])


class Heredocs(unittest.TestCase):
    def test_a_body_is_taken_out_of_the_text_and_given_to_its_redirection(self):
        commands = reader.parse("cat > f <<'EOF'\ngit commit -m x; cargo build\nEOF\nls")

        self.assertEqual(words("cat > f <<'EOF'\nx\nEOF\nls"), [["cat"], ["ls"]])
        self.assertEqual(commands[0].redirects[1].heredoc.body, "git commit -m x; cargo build\n")
        self.assertEqual(commands[0].redirects[0].target.value(), "f")

    def test_an_unquoted_tag_with_expansions_has_no_known_text(self):
        self.assertIsNone(reader.parse("cat <<EOF\n$X\nEOF")[0].redirects[0].heredoc.text())
        quoted = reader.parse("cat <<'EOF'\n$X\nEOF")[0].redirects[0].heredoc
        self.assertEqual(quoted.text(), "$X\n")

    def test_a_heredoc_inside_a_substitution_closes_with_it(self):
        (commit,) = reader.parse("git commit -m \"$(cat <<'EOF'\nmsg\nEOF\n)\"")
        (inner,) = commit.words[3].substitutions()

        self.assertEqual(inner[0].redirects[0].heredoc.body, "msg\n")


class Words(unittest.TestCase):
    def test_variables_resolve_from_the_environment_given(self):
        self.assertEqual(words('echo "$A-${B}" \'$C\'', {"A": "1", "B": "2"}),
                         [["echo", "1-2", "$C"]])

    def test_what_cannot_be_known_has_no_value(self):
        self.assertEqual(words('echo "$UNSET" $(date) `date` $((1+2)) $1'),
                         [["echo", None, None, None, None, None]])

    def test_only_an_unquoted_name_makes_an_assignment(self):
        (command,) = reader.parse('T="a b"')
        self.assertEqual([(n, v.value()) for n, v in reader.assignments_only(command)],
                         [("T", "a b")])
        self.assertIsNone(reader.assignments_only(reader.parse('"T=a" b')[0]))


if __name__ == "__main__":
    unittest.main()
