#!/usr/bin/env python3
"""A showcase scenario (specs 0005 and 0007): `scenarios/<name>.json`, read or refused with
the reason.

    {"title": "The room from spec 0003", "start": "entry",
     "stills": [{"name": "room", "after_frames": 30}],
     "inputs": [{"hold": [], "frames": 30}, {"hold": ["d"], "frames": 100}],
     "clip": {"from_frame": 1, "frames": 300}}

`start`, `inputs` and `clip` are optional. Any other key is refused, so a file written for a
later format fails loudly instead of being half-played. A scenario becomes the game's
arguments: `--start <space>` for its start, one `--still <frames>:<path>` per still, one
`--hold <first>:<last>:<keys>` per segment that holds keys (segments run back to back from
frame 1), and `--clip <first>:<last>:<dir>`.
"""

import json
import re
from dataclasses import dataclass
from pathlib import Path

KEBAB = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
# A space's name in the content's `spaces` (content/base/room.json5): snake_case.
SPACE = re.compile(r"^[a-z0-9]+(_[a-z0-9]+)*$")
SCENARIO_KEYS = {"title", "stills"}
OPTIONAL_KEYS = {"start", "inputs", "clip"}
STILL_KEYS = {"name", "after_frames"}
SEGMENT_KEYS = {"hold", "frames"}
CLIP_KEYS = {"from_frame", "frames"}
# The keys the client maps to a command (frontends/bevy-client/src/keys.rs): walking, and
# Shift to run and Space to jump, which jumps when it is let go.
KEYS = {"w", "a", "s", "d", "up", "down", "left", "right", "shift", "space"}
MAX_CLIP_FRAMES = 600


class ScenarioError(ValueError):
    """A scenario file that can't be played, with the reason."""


@dataclass(frozen=True)
class Still:
    name: str
    after_frames: int


@dataclass(frozen=True)
class Segment:
    hold: tuple
    frames: int


@dataclass(frozen=True)
class Clip:
    from_frame: int
    frames: int


@dataclass(frozen=True)
class Scenario:
    name: str
    title: str
    stills: tuple
    inputs: tuple = ()
    clip: Clip | None = None
    start: str | None = None


def _object(value, keys, where, optional=frozenset()):
    if not isinstance(value, dict):
        raise ScenarioError(f"{where} must be an object")
    unknown = sorted(set(value) - keys - optional)
    if unknown:
        raise ScenarioError(f"{where} has unknown keys: {', '.join(unknown)}")
    missing = sorted(keys - set(value))
    if missing:
        raise ScenarioError(f"{where} is missing: {', '.join(missing)}")
    return value


def _kebab(name, where):
    if not isinstance(name, str) or not KEBAB.match(name):
        raise ScenarioError(f"{where}: name {name!r} isn't kebab-case")
    return name


def _whole(fields, key, where, most=None):
    value = fields[key]
    if isinstance(value, bool) or not isinstance(value, int) or value < 1 or \
            (most is not None and value > most):
        limit = f" and at most {most}" if most is not None else ""
        raise ScenarioError(f"{where}: {key} must be a whole number of at least 1{limit}")
    return value


def _still(value, where):
    fields = _object(value, STILL_KEYS, where)
    return Still(_kebab(fields["name"], where), _whole(fields, "after_frames", where))


def _segment(value, where):
    fields = _object(value, SEGMENT_KEYS, where)
    hold = fields["hold"]
    if not isinstance(hold, list):
        raise ScenarioError(f"{where}: hold must list keys")
    unknown = [key for key in hold if key not in KEYS]
    if unknown:
        raise ScenarioError(f"{where}: unknown keys to hold: {unknown}; "
                            f"known: {', '.join(sorted(KEYS))}")
    repeated = sorted({key for key in hold if hold.count(key) > 1})
    if repeated:
        raise ScenarioError(f"{where}: keys held twice: {', '.join(repeated)}")
    return Segment(tuple(hold), _whole(fields, "frames", where))


def _inputs(listed, where):
    if listed is None:
        return ()
    if not isinstance(listed, list) or not listed:
        raise ScenarioError(f"{where}: inputs must list at least one segment")
    return tuple(_segment(value, f"{where}, input {i}") for i, value in enumerate(listed))


def _clip(value, where):
    if value is None:
        return None
    fields = _object(value, CLIP_KEYS, f"{where}, clip")
    return Clip(_whole(fields, "from_frame", f"{where}, clip"),
                _whole(fields, "frames", f"{where}, clip", most=MAX_CLIP_FRAMES))


def _start(value, where):
    if value is None:
        return None
    if not isinstance(value, str) or not SPACE.match(value):
        raise ScenarioError(f"{where}: start {value!r} isn't a space's snake_case name")
    return value


def parse(name, data, where="scenario"):
    """The scenario called `name` from its decoded JSON `data`."""
    fields = _object(data, SCENARIO_KEYS, where, OPTIONAL_KEYS)
    title = fields["title"]
    if not isinstance(title, str) or not title.strip():
        raise ScenarioError(f"{where}: title must be a non-empty string")
    listed = fields["stills"]
    if not isinstance(listed, list) or not listed:
        raise ScenarioError(f"{where}: stills must list at least one still")
    stills = tuple(_still(value, f"{where}, still {i}") for i, value in enumerate(listed))
    names = [still.name for still in stills]
    repeated = sorted({n for n in names if names.count(n) > 1})
    if repeated:
        raise ScenarioError(f"{where}: still names repeat: {', '.join(repeated)}")
    return Scenario(_kebab(name, where), title, stills, _inputs(fields.get("inputs"), where),
                    _clip(fields.get("clip"), where), _start(fields.get("start"), where))


def load(path):
    """The scenario in the file at `path`, named after the file."""
    path = Path(path)
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        raise ScenarioError(f"{path.name}: {error}") from error
    return parse(path.stem, data, path.name)


def still_file(scenario, still, prefix):
    """The file name a still is saved as."""
    return f"{prefix}{scenario.name}-{still.name}.png"


def clip_file(scenario, prefix):
    """The file name a scenario's clip is saved as."""
    return f"{prefix}{scenario.name}.webm"


def clip_frames_dir(scenario, out_dir, prefix):
    """The folder the game saves a scenario's clip frames in."""
    return Path(out_dir) / f"{prefix}{scenario.name}-clip"


def _holds(scenario):
    """`--hold` arguments: segments back to back from frame 1, empty ones skipped."""
    arguments, first = [], 1
    for segment in scenario.inputs:
        last = first + segment.frames - 1
        if segment.hold:
            arguments += ["--hold", f"{first}:{last}:{','.join(segment.hold)}"]
        first = last + 1
    return arguments


def game_arguments(scenario, out_dir, prefix):
    """The game's arguments to play the scenario and save its stills and clip frames."""
    arguments = [] if scenario.start is None else ["--start", scenario.start]
    for still in scenario.stills:
        path = Path(out_dir) / still_file(scenario, still, prefix)
        arguments += ["--still", f"{still.after_frames}:{path}"]
    arguments += _holds(scenario)
    if scenario.clip is not None:
        first = scenario.clip.from_frame
        last = first + scenario.clip.frames - 1
        arguments += ["--clip", f"{first}:{last}:{clip_frames_dir(scenario, out_dir, prefix)}"]
    return arguments
