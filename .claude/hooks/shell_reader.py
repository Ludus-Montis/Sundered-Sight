"""A small, lenient reader of Bash command lines, shared by the PreToolUse hooks.

A hook sees a command before it runs. To tell a real `git commit` or `cargo build` from
text that only mentions one, it needs the command's structure, not a split on separators:
- simple commands and how they are joined (`;`, `&&`, `||`, `&`, `|`, newlines, `( )`),
- words with their quoting, so a quoted `; cargo build` stays inside its word,
- `$NAME` and `${NAME}`, resolved later from assignments the caller tracks,
- command substitutions `$(…)` and backquotes, kept as nested scripts,
- redirections, and heredoc bodies, which are taken out of the command text so nothing
  in them reads as a command; the caller gets each body on its redirection.
It never fails: text it can't follow ends a word, a command or the script.

Known limits: no aliases, functions, globbing, brace, tilde or arithmetic expansion,
and no control-flow semantics (the words of `if`, `for`, `while` are read as commands).
A heredoc ends on a line that is its tag give or take spaces, where Bash wants the tag
alone (after tab-stripping for `<<-`), so a body line like ` EOF ` ends it early here.
"""

import re
from dataclasses import dataclass, field

METACHARS = " \t\n;&|()<>"
REDIRECTS = ("&>>", "&>", "<<<", "<<-", "<<", ">>", ">&", "<&", ">|", "<>", ">", "<")
NAME = re.compile(r"[A-Za-z_]\w*")
ASSIGNMENT = re.compile(r"([A-Za-z_]\w*)=")
FD = re.compile(r"\d+(?=[<>])")
SPECIAL_PARAMETERS = "0123456789@*#?$!-"
# Words that can stand before a command without being it.
PREFIXES = {"!", "{", "}", "if", "then", "elif", "else", "while", "until", "do", "time"}
SHELLS = {"bash", "sh", "dash", "zsh"}


@dataclass
class Heredoc:
    body: str = ""
    expands: bool = True  # an unquoted tag: `$`, backquotes and `\` in the body are live

    def text(self):
        """The body as the command receives it, or None if expansion could change it."""
        if self.expands and any(c in self.body for c in "$`\\"):
            return None
        return self.body


@dataclass
class Word:
    """Literal text (str), ("var", name), ("sub", script) or ("unknown",) parts."""

    parts: list = field(default_factory=list)
    raw: str = ""

    def literal(self, text):
        if self.parts and isinstance(self.parts[-1], str):
            self.parts[-1] += text
        else:
            self.parts.append(text)

    def value(self, env=None, run=None):
        """The word's text with `env`'s variables and `run`'s substitution output, or None
        if any part can't be known before the command runs."""
        out = []
        for part in self.parts:
            if isinstance(part, str):
                out.append(part)
            elif part[0] == "var" and (env or {}).get(part[1]) is not None:
                out.append(env[part[1]])
            elif part[0] == "sub" and run and (text := run(part[1])) is not None:
                out.append(text.rstrip("\n"))
            else:
                return None
        return "".join(out)

    def substitutions(self):
        return [part[1] for part in self.parts if not isinstance(part, str) and part[0] == "sub"]

    def assignment(self):
        """(name, value word) if this word is `NAME=value`, else None. The name and `=`
        must be unquoted, as Bash requires."""
        first = self.parts[0] if self.parts else None
        match = ASSIGNMENT.match(self.raw)
        if not match or not isinstance(first, str) or not first.startswith(match[1] + "="):
            return None
        return match[1], Word([first[len(match[1]) + 1:], *self.parts[1:]], self.raw)


@dataclass
class Redirect:
    op: str
    fd: str = ""
    target: Word | None = None
    heredoc: Heredoc | None = None


@dataclass
class Command:
    """A simple command. `piped`: its stdin is the previous command's stdout."""

    words: list = field(default_factory=list)
    redirects: list = field(default_factory=list)
    piped: bool = False


def parse(text):
    """The commands of `text`, in order (subshells flattened; substitutions nested)."""
    return _Reader(text).script()


def assignments_only(command):
    """The (name, value word) pairs if every word of `command` is an assignment
    (`export` included), which sets them for the rest of the line; else None."""
    words = command.words
    if words and words[0].raw == "export":
        words = words[1:]
    pairs = [word.assignment() for word in words]
    return pairs if pairs and all(pairs) else None


def simple_commands(commands, env=None):
    """(words, values) for each command that would run: those in `commands`, in their
    substitutions (listed first) and in scripts they hand a shell. Leading `NAME=value`
    prefixes and keywords such as `if` or `do` are dropped; a value is None where the
    word can't be read before the call runs. A plain assignment sets `env` for the
    commands after it, except in a script handed to a shell, which runs in a child."""
    env = {} if env is None else env
    for command in commands:
        for word in command.words + [r.target for r in command.redirects if r.target]:
            for inner in word.substitutions():
                yield from simple_commands(inner, env)
        if pairs := assignments_only(command):
            env.update({name: value.value(env) for name, value in pairs})
            continue
        words = list(command.words)
        while words and (words[0].assignment() or words[0].value(env) in PREFIXES):
            words.pop(0)
        if not words:
            continue
        values = [w.value(env) for w in words]
        yield words, values
        if values[0] in SHELLS:
            yield from simple_commands(handed_to_shell(command, values), dict(env))


def handed_to_shell(command, values):
    """The commands a shell is handed with `-c '…'` or as a heredoc on stdin."""
    if "-c" in values[1:-1]:
        script = values[values.index("-c") + 1]
        return parse(script) if script is not None else []
    if all(v is not None and v.startswith("-") for v in values[1:]):
        bodies = [r.heredoc.body for r in command.redirects if r.heredoc]
        return [c for body in bodies for c in parse(body)]
    return []


class _Reader:
    def __init__(self, text):
        self.text, self.pos, self.pending = text, 0, []

    def at(self, *prefixes):
        return self.text.startswith(prefixes, self.pos)

    def script(self, closer=None):
        commands, current = [], Command()

        def finish(piped=False):
            nonlocal current
            if current.words or current.redirects:
                commands.append(current)
            current = Command(piped=piped)

        while self.pos < len(self.text):
            start, char = self.pos, self.text[self.pos]
            if char in " \t" or self.at("\\\n"):
                self.pos += 1 if char in " \t" else 2
            elif char == "\n":
                self.pos += 1
                finish()
                self.read_heredocs()
            elif char == "#":  # here always at a word's start, where Bash reads a comment
                end = self.text.find("\n", self.pos)
                self.pos = len(self.text) if end == -1 else end
            elif closer and char == closer:
                self.pos += 1
                break
            elif self.at("&&", "||"):
                self.pos += 2
                finish()
            elif self.at("|&", "|"):
                self.pos += 2 if self.at("|&") else 1
                finish(piped=True)
            elif fd := self.redirect_fd():
                self.pos += len(fd)
                current.redirects.append(self.redirect(fd))
            elif self.at(*REDIRECTS):
                current.redirects.append(self.redirect(""))
            elif char in ";&()":
                self.pos += 1
                finish()
            else:
                current.words.append(self.word())
            self.pos = max(self.pos, start + 1)
        finish()
        return commands

    def redirect_fd(self):
        match = FD.match(self.text, self.pos)
        return match[0] if match else ""

    def redirect(self, fd):
        op = next(op for op in REDIRECTS if self.at(op))
        self.pos += len(op)
        while self.at(" ", "\t"):
            self.pos += 1
        target = self.word()
        if op in ("<<", "<<-"):
            heredoc = Heredoc(expands=not any(q in target.raw for q in "'\"\\"))
            self.pending.append((target.value() or target.raw, op == "<<-", heredoc))
            return Redirect(op, fd, None, heredoc)
        return Redirect(op, fd, target)

    def word(self):
        word, start = Word(), self.pos
        while self.pos < len(self.text) and self.text[self.pos] not in METACHARS:
            char = self.text[self.pos]
            if char == "\\":
                escaped = self.text[self.pos + 1:self.pos + 2]
                if escaped != "\n":
                    word.literal(escaped)
                self.pos += 2
            elif char == "'":
                end = self.closing("'", self.pos + 1)
                word.literal(self.text[self.pos + 1:end])
                self.pos = end + 1
            elif char == '"':
                self.double_quoted(word)
            elif char in "$`":
                self.expansion(word)
            else:
                word.literal(char)
                self.pos += 1
        word.raw = self.text[start:self.pos]
        return word

    def closing(self, quote, start):
        end = self.text.find(quote, start)
        return len(self.text) if end == -1 else end

    def double_quoted(self, word):
        self.pos += 1
        while self.pos < len(self.text) and self.text[self.pos] != '"':
            char = self.text[self.pos]
            if char == "\\" and self.text[self.pos + 1:self.pos + 2] in ('$', '`', '"', "\\", "\n"):
                word.literal(self.text[self.pos + 1].replace("\n", ""))
                self.pos += 2
            elif char in "$`":
                self.expansion(word)
            else:
                word.literal(char)
                self.pos += 1
        self.pos += 1

    def expansion(self, word):
        """A `$…` or backquote at self.pos, added to `word` as a part."""
        rest = self.text[self.pos + 1:]
        if self.at("`"):
            end = self.closing("`", self.pos + 1)
            inner = self.text[self.pos + 1:end].replace("\\`", "`")
            word.parts.append(("sub", _Reader(inner).script()))
            self.pos = end + 1
        elif rest.startswith("(("):
            self.pos = self.matching_paren(self.pos + 1)
            word.parts.append(("unknown",))
        elif rest.startswith("("):
            self.pos += 2
            word.parts.append(("sub", self.script(closer=")")))
        elif rest.startswith("{"):
            end = self.closing("}", self.pos + 2)
            inner = self.text[self.pos + 2:end]
            word.parts.append(("var", inner) if NAME.fullmatch(inner) else ("unknown",))
            self.pos = end + 1
        elif match := NAME.match(rest):
            word.parts.append(("var", match[0]))
            self.pos += 1 + len(match[0])
        elif rest[:1] and rest[0] in SPECIAL_PARAMETERS + "'":
            word.parts.append(("unknown",))
            self.pos = self.closing("'", self.pos + 2) + 1 if rest[0] == "'" else self.pos + 2
        else:
            word.literal("$")
            self.pos += 1

    def matching_paren(self, start):
        """The index just past the `)` that closes the `(` at `start`."""
        depth = 0
        for index in range(start, len(self.text)):
            depth += {"(": 1, ")": -1}.get(self.text[index], 0)
            if depth == 0:
                return index + 1
        return len(self.text)

    def read_heredocs(self):
        """Take the bodies of the heredocs opened on the line just read out of the text."""
        for tag, strip_tabs, heredoc in self.pending:
            lines = []
            while self.pos < len(self.text):
                end = self.text.find("\n", self.pos)
                end = len(self.text) if end == -1 else end
                line = self.text[self.pos:end]
                line = line.lstrip("\t") if strip_tabs else line
                if line.strip() == tag:
                    self.pos = end + 1
                    break
                after = line.lstrip().removeprefix(tag)
                if after != line.lstrip() and after.lstrip().startswith(")"):
                    # `EOF)` closes a $(: the line, past any tabs and spaces, starts with
                    # the tag (checked above), so the first tag from here is that one.
                    self.pos = self.text.index(tag, self.pos) + len(tag)
                    break
                lines.append(line)
                self.pos = end + 1
            heredoc.body = "".join(line + "\n" for line in lines)
        self.pending = []
