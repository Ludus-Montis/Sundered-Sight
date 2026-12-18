#!/usr/bin/env python3
"""A showcase scenario (spec 0005): `scenarios/<name>.json`, read or refused with the reason.

    {"title": "The room from spec 0003", "stills": [{"name": "room", "after_frames": 30}]}

Any other key is refused, so a file written for a later format (timed inputs, a clip)
fails loudly instead of being half-played. A scenario becomes the spike's arguments: one
`--still <frames>:<path>` per still.
"""

import json
import re
from dataclasses import dataclass
from pathlib import Path

KEBAB = re.compile(r"^[a-z0-9]+(-[a-z0-9]+)*$")
SCENARIO_KEYS = {"title", "stills"}
STILL_KEYS = {"name", "after_frames"}


class ScenarioError(ValueError):
    """A scenario file that can't be played, with the reason."""


@dataclass(frozen=True)
class Still:
    name: str
    after_frames: int


@dataclass(frozen=True)
class Scenario:
    name: str
    title: str
    stills: tuple


def _object(value, keys, where):
    if not isinstance(value, dict):
        raise ScenarioError(f"{where} must be an object")
    unknown = sorted(set(value) - keys)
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


def _still(value, where):
    fields = _object(value, STILL_KEYS, where)
    frames = fields["after_frames"]
    if isinstance(frames, bool) or not isinstance(frames, int) or frames < 1:
        raise ScenarioError(f"{where}: after_frames must be a whole number of at least 1")
    return Still(_kebab(fields["name"], where), frames)


def parse(name, data, where="scenario"):
    """The scenario called `name` from its decoded JSON `data`."""
    fields = _object(data, SCENARIO_KEYS, where)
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
    return Scenario(_kebab(name, where), title, stills)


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


def spike_arguments(scenario, out_dir, prefix):
    """The spike's arguments to take the scenario's stills into `out_dir`."""
    arguments = []
    for still in scenario.stills:
        path = Path(out_dir) / still_file(scenario, still, prefix)
        arguments += ["--still", f"{still.after_frames}:{path}"]
    return arguments
