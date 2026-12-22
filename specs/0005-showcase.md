---
status: green
---

# Spec 0005: The showcase

A step between slices (roadmap), brought over from Abhelm's showcase and simplified. CI runs
the playable Bevy spike, takes stills at named moments of a scenario, and shows them where
the owner looks: on each PR that changes the game, on each release, and on a GitHub Pages
site listing versions newest first. The captures show what the player sees, from the real
spike, not a separate renderer. Decision 0019 records how.

**Unlocks:** slice 2's PR shows the character standing (spec 0004's showcase moments), and
a clip of it walking once timed inputs and clips arrive.

## Who writes what
The owner asked the agent to build this step: the spec, the tests and the code.

## What the owner sees
- **On a PR that changes the game:** one comment, edited in place on every push, with a
  still of each scenario's moments, named after the commit it shows. If the capture fails,
  the same comment says so and links the run; the PR's checks don't change.
- **On a release** (`feat`, `fix`, `perf` or breaking, Decision 0004): its stills attached
  to the GitHub Release beside the zips, as `showcase-<scenario>-<still>.png`.
- **On the site** (<https://ludus-montis.github.io/Sundered-Sight/>): versions newest
  first, each with its stills. A release also attaches `showcase.json`, the capture's report,
  which gives the site each scenario's title.
- **Latest on main** (added 2026-12-20, by the owner): `main`'s latest capture, at the top
  of the site above the versions. `main` is captured on each push that changes the game, a
  scenario or the showcase tooling, and by hand (`workflow_dispatch` on the release
  workflow), so the site shows the game before its next release.

The first scenario, `scenarios/the-room.json`, starts the spike, waits for the first frames
to render and takes one still: spec 0003's room.

## Scenarios
One JSON file per scenario in `scenarios/`, named `<scenario>.json` (kebab-case):

```json
{
  "title": "The room from spec 0003",
  "stills": [{ "name": "room", "after_frames": 30 }]
}
```

- `title`: one line a viewer reads beside the stills.
- `stills`: at least one; each `name` is kebab-case and unique in the scenario, and is
  taken once `after_frames` frames (a whole number, at least 1) have run.

Any other key is refused, so a file written for a later format fails loudly rather than
being half-played. Timed inputs and a clip (slice 2's walk) will be new keys, added when a
slice needs them.

## Requirements and acceptance criteria
Python tooling under `ci/showcase/`, tested with `unittest` in CI's tooling step; the
spike's capture flag is tested beside its file. Test names in brackets.

### R1: A scenario file is read, or refused with the reason (`test_scenario.py`)
- A valid file gives its name (from the file name), title and stills.
  [`test_a_valid_scenario_is_read`]
- A file missing its title or stills, with no stills, or with an unknown key is refused,
  naming the problem. [`test_a_missing_or_unknown_key_is_refused`]
- A still with a missing, non-kebab-case or repeated name, or a frame count that isn't a
  whole number of at least 1, is refused. [`test_a_bad_still_is_refused`]
- A scenario becomes the spike's arguments: one `--still <frames>:<path>` per still, each
  path `<out>/<prefix><scenario>-<still>.png`. [`test_a_scenario_becomes_the_spikes_arguments`]
- A scenario file's name is kebab-case, and every file in `scenarios/` is valid.
  [`test_a_scenario_file_must_have_a_kebab_case_name`,
  `test_the_repositorys_scenarios_are_valid`]

### R2: The spike saves a still at each requested frame, then quits
(`engines/bevy-spike/src/capture.tests.rs`)
- Without `--still`, the spike runs as before and captures nothing.
  [`no_arguments_capture_nothing`]
- `--still <frames>:<path>` is read; it may repeat. A malformed one is an error naming it.
  [`stills_are_read_from_the_arguments`, `a_malformed_still_is_an_error`]
- A still is due once its frame count has run, and the plan is done once every still is
  taken and saved. [`a_still_is_due_once_its_frames_have_run`,
  `the_plan_is_done_when_every_still_is_saved`]
- Without stills, the plan is never done, so a played spike never quits by itself.
  [`a_plan_without_stills_is_never_done`]

Rendering and saving themselves have no tests; the capture run in CI shows them.

### R3: Capturing runs every scenario and reports what it made (`test_capture.py`)
- Each scenario in the folder, in name order, runs the spike once with its arguments, and
  the report lists its title and still files. [`test_every_scenario_is_captured_in_order`]
- A run that fails, times out or leaves a still missing marks that scenario failed with the
  reason, and the others still run; the command exits non-zero.
  [`test_a_failed_scenario_is_reported_and_the_rest_still_run`,
  `test_an_invalid_scenario_is_reported_without_running`,
  `test_main_writes_the_report_and_exits_non_zero_on_a_failure`]

### R4: The PR comment shows the stills, or says the capture failed (`test_comment.py`)
- It starts with a marker, so it is found and edited in place.
  [`test_the_comment_is_marked`]
- It names the commit, and shows each scenario's title and stills from their URLs.
  [`test_the_comment_shows_each_scenarios_stills`]
- A failed scenario is listed with its reason; a failed capture says so and links the run.
  [`test_failures_are_said_in_the_comment`]

### R6: The Pages site lists versions newest first, with their stills
(`tools/site/test_build.py`)
- Versions are the published `vMAJOR.MINOR.PATCH` releases, newest first by version, not
  by name; drafts, pre-releases and other tags are left out.
  [`test_versions_are_listed_newest_first`, `test_only_published_version_releases_are_listed`]
- A version shows its date, a link to its release, and each captured scenario's title and
  stills, from the release's `showcase.json` and assets. A still missing from the release,
  or a failed scenario, is left out. [`test_a_version_shows_its_stills_from_its_assets`,
  `test_stills_missing_from_the_release_and_failed_scenarios_are_left_out`]
- A version without stills says so; a site without versions says so; titles are escaped.
  [`test_the_page_shows_each_version_and_its_stills`, `test_a_site_without_versions_says_so`]
- The page is built from data fetched at build time, never committed.
  [`test_main_writes_the_page_from_fetched_data`]

### R5: The workflow (by its runs)
- The capture reuses the release workflow's Linux build of the PR (Decision 0004): a game
  binary is never built only for the showcase.
- A PR that changes the game, a scenario or this tooling gets a capture; others don't.
- Every capture step is advisory: a failure never fails the PR's checks or blocks a
  release.
- A PR's stills are kept on the `showcase-prs` pre-release; a new capture of a PR replaces
  its older stills.
- `main`'s latest capture is kept on the `showcase-main` pre-release, named after its
  commit; a new capture replaces it and rebuilds the site.

### R8: Each version shows its release notes (`tools/site/test_build.py`)
Added 2026-12-20, by the owner: a version shows its notes with or without stills.
- A version shows its release's notes (git-cliff's Markdown): `###` sections, `-` items,
  `**bold**`, `` `code` `` and `(#N)` as a link to its PR; the `## [version]` heading isn't
  repeated. [`test_a_version_shows_its_release_notes`]
- Everything else in the notes is escaped, the repository's address included.
  [`test_notes_are_escaped`, `test_notes.py`: `test_the_repository_address_is_escaped`]
- Notes are read in one pass: code is left as written, and bold never spans it.
  [`test_notes.py`: `test_code_is_left_as_written`, `test_bold_does_not_span_code`,
  `test_bold_and_pull_requests_still_render`]
- Notes show beside stills and in a version without them; a version without notes shows
  none. [`test_notes_show_beside_stills_and_without_them`,
  `test_a_version_without_notes_shows_none`]

### R7: The site shows main's latest capture above the versions
(`tools/site/test_build.py`)
- It is read from the `showcase-main` pre-release: its name, the date its stills were last
  updated, and each captured scenario's stills; it is never listed as a version.
  [`test_the_latest_main_capture_is_read_from_its_pre_release`,
  `test_the_main_capture_is_not_listed_as_a_version`]
- Without that pre-release or its `showcase.json`, there is no latest section.
  [`test_without_a_main_capture_there_is_no_latest`,
  `test_without_a_main_capture_the_page_has_no_latest_section`]
- It comes before the versions. [`test_the_latest_main_capture_comes_before_the_versions`]

## Out of scope
- Timed inputs, clips and replays: when slice 2's walking lands. Timed inputs and clips
  are spec 0007.
- Abhelm's binary store, milestones, behaviour checks and truth sidecar.
- Captures on Windows; comparing stills between versions.

## Settled with the owner (2026-12-19)
- **Format and size:** PNG at the spike's window size, 1280×720.
- **How long captures are kept:** a PR keeps only its latest capture, forever; a release
  keeps its stills as long as the release.

## Done when
A PR that changes the game shows the room's still in its comment, the site lists the
releases, CI is green, and this spec's status is `green`.
