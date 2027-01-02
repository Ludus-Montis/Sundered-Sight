---
status: green
---

# Spec 0007: Showcase clips

A step on the showcase (spec 0005, roadmap step 1½). A scenario can now hold keys on given
ticks and record a clip, and the showcase shows the clip wherever it shows stills. The
first clip is spec 0004's showcase moment: the character walks east across the floor,
climbs the lower and upper steps, then walks north into the wall and stops there.
Decisions 0079-1 (scripted keys on a tick clock) and 0079-2 (clips as WebM, everywhere)
record the choices.

**Unlocks:** every later slice can show behaviour that moves, not only a moment of it.

## Who writes what
The owner asked the agent to write both the tests and the code (2026-12-21), as for spec
0005. The spike's Rust tests compile Bevy, so they run in CI and on the owner's machine,
not in a cloud session.

## What the owner sees
- **On a PR that changes the game:** the showcase comment, as before, with a link to each
  scenario's clip under its stills. A comment made through the API can't embed a video, so
  the clip is a link. It plays in the browser.
- **On a release:** `showcase-<scenario>.webm` attached beside the stills.
- **On the site:** each version and main's latest capture play the clip in the page, with
  its first still as the poster.

## Scenarios
Two new keys in `scenarios/<scenario>.json`; both are optional, and any other key is still
refused:

```json
{
  "title": "A character in the room (spec 0004)",
  "stills": [
    { "name": "room", "after_frames": 30 },
    { "name": "at-the-west-wall", "after_frames": 130 },
    { "name": "at-the-north-wall", "after_frames": 240 },
    { "name": "on-the-upper-step", "after_frames": 500 },
    { "name": "at-the-end", "after_frames": 600 }
  ],
  "inputs": [
    { "hold": [], "frames": 30 },
    { "hold": ["a", "d"], "frames": 30 },
    { "hold": ["w", "a"], "frames": 70 },
    { "hold": ["w", "d"], "frames": 110 },
    { "hold": ["s"], "frames": 10 },
    { "hold": ["d"], "frames": 120 },
    { "hold": ["s"], "frames": 130 },
    { "hold": ["a"], "frames": 70 },
    { "hold": [], "frames": 30 }
  ],
  "clip": { "from_frame": 1, "frames": 600 }
}
```

- **The clock.** When the spike captures, each frame after the first runs exactly one
  simulation tick, whatever the frame took to render; the first only starts Bevy's clock.
  So frame *n* always shows tick *n* − 1, and a script or clip is the same on CI's software
  renderer as on a fast machine (Decision 0079-1). When the spike is played, its clock is
  real time, as before.
- **`inputs`:** segments in order, back to back from frame 1. Each one holds its keys for
  `frames` frames (a whole number, at least 1), then lets them go. `hold` lists keys the
  spike maps to an intent: `w`, `a`, `s`, `d`, `up`, `down`, `left`, `right`, with no key
  twice; `[]` holds nothing. After the last segment, no key is held. The keys go through
  the same mapping as a player's (`player::intent_from`), so a script survives the step
  where keys become api commands (3a).
- **`clip`:** the frames `from_frame` (at least 1) to `from_frame + frames - 1`, at most 600
  frames (20 s). One clip per scenario, saved as `<prefix><scenario>.webm`.

The script above plays out spec 0004's acceptance criteria, as the owner play-tested them
(2026-12-22), from the spawn point at (2.5, 2.5) at 0.05 m a tick:

| Frames | Held | What it shows | Spec 0004 |
|---|---|---|---|
| 1–30 | nothing | It stands still until told to walk | R6 |
| 31–60 | A and D | Opposite keys cancel: it stays put | the spike's keys |
| 61–130 | W and A | A diagonal at full speed, then into the west wall at an angle at x ≈ 1, where it stops rather than sliding | R6, R7, known limits |
| 131–240 | W and D | A diagonal up onto the soil bed (0.25 m) and down off it, then into the north wall at an angle | R7 |
| 241–250 | S | A step back from the wall | R6 |
| 251–370 | D | East along the room, into the east wall at x ≈ 9 | R6, R7 |
| 371–500 | S | South up the lower (0.5 m) and upper (1 m) steps, into the south wall | R7 |
| 501–570 | A | West down both steps to the floor | R7 |
| 571–600 | nothing | It stands, its last intent replaced | R6 |

The agent replayed the script against `game-sim` with the room's fills before pushing it.
Stills are taken standing, at the west and north walls, on the upper step and at the end.

## Requirements and acceptance criteria
Python under `ci/showcase/` and `tools/site/`, tested with `unittest` in CI's tooling step;
the spike's flags beside their file. Test names in brackets.

### R1: A scenario's inputs and clip are read, or refused with the reason (`test_scenario.py`)
- Inputs are read as segments in order, each with its keys and frame count.
  [`test_inputs_are_read_as_segments_in_order`]
- A segment with an unknown or repeated key, a missing or unknown field, or a frame count
  that isn't a whole number of at least 1 is refused; so is an empty `inputs` list.
  [`test_a_bad_input_segment_is_refused`]
- A clip is read with its first frame and frame count.
  [`test_a_clip_is_read`]
- A clip with a missing or unknown field, a first frame below 1, or a frame count below 1
  or above 600 is refused. [`test_a_bad_clip_is_refused`]
- A scenario without `inputs` or `clip` is read as before.
  [`test_a_scenario_without_inputs_or_clip_is_read_as_before`]
- Inputs become one `--hold <first>:<last>:<keys>` per segment that holds keys (keys
  joined by commas, frames counted from 1 and back to back); a segment holding nothing
  gives no argument. [`test_inputs_become_hold_arguments`]
- A clip becomes `--clip <first>:<last>:<dir>`, with its frames saved in
  `<out>/<prefix><scenario>-clip/`. [`test_a_clip_becomes_a_clip_argument`]

### R2: When capturing, each frame runs exactly one tick (`engines/bevy-spike/src/capture.tests.rs`)
- With any capture argument, each update of the app after the first runs the fixed step
  exactly once, however much real time passed; the first runs none.
  [`each_frame_runs_exactly_one_tick_when_capturing`]
- Without capture arguments, the app's clock is left as it was.
  [`the_clock_is_left_alone_when_playing`]

### R3: The spike holds the scripted keys on their frames (`capture.tests.rs`)
- `--hold <first>:<last>:<keys>` is read, and may repeat. A malformed one is an error
  naming it: first frame 0 or after last, an unknown key, no keys.
  [`holds_are_read_from_the_arguments`, `a_malformed_hold_is_an_error`]
- On a frame, the keys of every hold covering it are pressed, and every other scripted key
  is released. [`keys_are_held_on_their_frames_only`]
- A held key reaches the character as a pressed key would: with `d` held, the player's
  intent is to move east. [`a_held_key_steers_like_a_pressed_one`]

### R4: The spike saves every frame of the clip (`capture.tests.rs`)
- `--clip <first>:<last>:<dir>` is read. A malformed one, or a second one, is an error
  naming it. [`a_clip_is_read_from_the_arguments`, `a_malformed_or_repeated_clip_is_an_error`]
- Each frame from first to last is due on that frame, as `<dir>/frame000000.png`,
  `frame000001.png`, … in order. [`each_clip_frame_is_due_on_its_frame`]
- The plan is done only once every still and every clip frame is saved.
  [`the_plan_waits_for_every_clip_frame`]
- With keys to hold but no still or clip, the spike is being played: the plan is never
  done. [`a_plan_without_stills_is_never_done`, from spec 0005, extended]

### R5: The frames become a WebM (`test_clip.py`)
Like Abhelm's showcase, which the owner asked to follow (Decision 0079-2).
- ffmpeg encodes the frames at 30 a second with VP9 (`-crf 36`, `yuv420p`), into
  `<prefix><scenario>.webm`. [`test_the_frames_become_a_vp9_webm_at_thirty_frames_a_second`]
- A clip over 5 MiB is encoded again at a bit rate that fits 90% of 5 MiB over its length.
  [`test_a_clip_over_five_megabytes_is_encoded_again_to_fit`]
- A failed encode, or no ffmpeg, gives the reason.
  [`test_a_failed_encode_gives_the_reason`]

### R6: Capturing reports each clip (`test_capture.py`)
- A scenario with a clip passes the spike its holds and clip, encodes the frames, and
  reports `"clip": "<file>"`; a scenario without one reports `"clip": null`.
  [`test_a_scenario_with_a_clip_reports_its_clip_file`]
- Missing clip frames or a failed encode mark that scenario failed with the reason, and
  the others still run. [`test_a_missing_or_unencoded_clip_fails_its_scenario`]
- A clip gives the spike more time: the timeout grows by a second per clip frame.
  [`test_a_clip_gives_the_spike_more_time`]

### R7: The PR comment links the clip (`test_comment.py`)
- A scenario with a clip has a `[▶ clip](<url>)` link after its stills; one without has
  none. [`test_a_clip_is_linked_in_the_comment`]

### R8: The site plays the clip (`tools/site/test_build.py`)
- A version, or main's latest capture, whose scenario has a clip in the report and among
  the release's assets shows `<video controls preload="none" poster="<first still>"
  src="<clip>">` and a link to download it.
  [`test_a_clip_plays_on_the_site`]
- A clip missing from the release, or a failed scenario's, is left out; the stills still
  show. [`test_a_clip_missing_from_the_release_is_left_out`]

### R9: Clips are kept like stills (the workflow, by its runs)
- The showcase job installs ffmpeg; a clip is advisory like everything else in it.
- A PR's clip goes to `showcase-prs` beside its stills, and a new capture of the PR
  replaces it; `main`'s goes to `showcase-main`, replaced the same way.
- A release attaches `showcase-<scenario>.webm` and keeps it as long as the release.
- The clip's frames are never uploaded.

### R10: The room's scenario records the walk
- `scenarios/the-room.json` holds the inputs, stills and clip above. [`test_scenario.py`: the check that every scenario in the repository is
  valid, from spec 0005]
- Reports and the site carry `"clip"` on every scenario, `null` without one, so two of
  spec 0005's tests that compare a scenario whole now expect it.
- Replayed frame by frame as a capture plays it (the plan holds the keys, the player's
  mapping makes the intent, the room's world steps from the second frame), the walk does
  what the table above says, so a change to the script, the room, the key mapping or the
  movement rule that breaks a leg fails in CI (`engines/bevy-spike/src/capture.tests.rs`;
  the owner asked for it, 2026-12-22):
  - Standing, A and D together, and the final stand don't move it.
    [`the_rooms_walk_stands_until_told_and_opposite_keys_cancel`]
  - Each diagonal moves equally on both axes at 0.05 m a tick, then stops dead against its
    wall for at least 15 frames, no further from the face than spec 0004 R7 allows.
    [`the_rooms_walk_goes_diagonally_and_stops_at_walls_without_sliding`]
  - It stands on 0, 0.25 and 0 m over the soil bed; 0, 0.5 and 1 m up the steps to the south
    wall; 1, 0.5 and 0 m back down; and reaches the east wall.
    [`the_rooms_walk_goes_up_and_down_the_bed_and_both_steps`]
- That the clip shows it is checked by watching it on this spec's PR.

## Out of scope
- Replays of a recorded play session, mouse input, and inputs other than the movement keys.
- Inline video in PR comments (the API can't embed one), GIF previews, and audio.
- Comparing clips between versions.

## Settled with the owner (2026-12-21)
- **Inputs:** held keys over frame counts, with one tick a frame while capturing
  (Decision 0079-1).
- **Format:** as Abhelm did: VP9 WebM through ffmpeg, 30 frames a second, re-encoded under
  5 MiB (Decision 0079-2).
- **Where:** everywhere stills go, kept by the stills' rules (Decision 0079-2).
- **A new spec**, rather than reopening spec 0005. Drafted as 0006; renumbered 0007 when spec
  0006 (the split, PR #80) merged first (2026-12-22).

## Interfaces the tests assume
| Where | Item | Shape |
|---|---|---|
| `scenario.py` | `Scenario.inputs` | A tuple of segments, each with `hold` (a tuple of key names) and `frames`; `()` without inputs |
| | `Scenario.clip` | `None`, or with `from_frame` and `frames` |
| | `clip_file(scenario, prefix)` | `"<prefix><scenario>.webm"` |
| | `clip_frames_dir(scenario, out_dir, prefix)` | `out_dir / "<prefix><scenario>-clip"` |
| | `spike_arguments(...)` | The `--still`s, then the `--hold`s, then the `--clip` |
| `clip.py` | `encode(frames_dir, out_path, ffmpeg="ffmpeg")` | `None` once encoded, or the reason it wasn't; `MAX_BYTES` is 5 MiB |
| `capture.py` | `capture_all(..., ffmpeg="ffmpeg")`, `main` | `main` takes ffmpeg's path as an optional fifth argument |
| | `spike_timeout(scenario, timeout)` | `timeout` plus a second per clip frame |
| `capture.rs` | `capture_args(args) -> Result<CaptureArgs, CaptureArgsError>` | Replaces `stills_from_args` |
| | `CaptureArgs` | `Debug`, `Default`, `PartialEq`; `pub stills: Vec<Still>`, `holds: Vec<Hold>`, `clip: Option<Clip>` |
| | `Hold`, `Clip` | `pub first`, `pub last: u32` (frames, inclusive); `Hold::keys: Vec<KeyCode>`, `Clip::dir: PathBuf` |
| | `CapturePlan::new(CaptureArgs)` | `next_frame() -> Vec<PathBuf>`: the screenshots due, stills before the clip frame; `hold_keys(&mut ButtonInput<KeyCode>)`: this frame's keys |
| | `CapturePlugin::from_args(args)` | `main.rs` passes `std::env::args().skip(1)` |

## Implementation notes (not requirements)
- Bevy 0.20's `TimeUpdateStrategy::FixedTimesteps(1)` runs the fixed loop once an update;
  its first update only starts the clock, as for any strategy.
- Bevy takes one screenshot of a window a frame and skips any other ("Duplicate render
  target for screenshot"), so a frame with a still and a clip frame due takes one
  screenshot, saved to both paths. The first capture on PR #79 timed out waiting for the
  skipped one.
- Pressing scripted keys in `ButtonInput<KeyCode>` after Bevy's input system, before
  `FixedUpdate`, leaves `step_world` and `intent_from` unchanged.
- `keep_stills.sh` keeps `<prefix>*.png` and `<prefix>*.webm`; the frames are in a
  subfolder, so its glob never sees them.

## Done when
A PR that changes the game shows the walk's clip linked from its comment, the site plays
it, CI is green, and this spec's status is `green`.

Met on 2026-12-22: PR #79's comment links the clip and its CI is green; after it merged,
`main`'s capture put the clip on `showcase-main` and the site rebuilt. The agent's session
couldn't reach the live site, so it rebuilt the page from the same release data with
`tools/site/build.py` and played the clip in Chromium (20 s, 1280×720).

## Later: jumping, running and a start (2027-01-02)
Once the character could run, jump and cross the trench (spec 0184, 4.1 and 4.2), the
showcase couldn't show it: a scenario held only the walking keys, and every one started in
the entry. Asked for by the owner after 4.2 merged.

- **Keys:** `shift` runs and `space` jumps, as a player's do (`keys.rs`): a jump begins when
  `space` goes down and launches when it's let go, so a held jump is a segment holding it
  followed by one that doesn't. The client maps them to `ShiftLeft` and `Space`.
- **`start`:** an optional space to start in, by its name in the content's `spaces`
  (snake_case, such as `guard_room`). It becomes the game's `--start <space>`, ahead of
  every other argument; without it the game starts where its content says.
- **`scenarios/the-trench.json`:** from the trench's start, a 25-frame run east (a strafe,
  as the camera starts looking north), a full 8-frame hold, and the jump across, with stills
  standing, crouched, in the air and across. Rehearsed headlessly on the world (4.2's
  content): take-off 0.4 m before the trench, landing 0.35 m past its far side; a 6-frame
  hold falls in.

### R4: A scenario jumps, runs and chooses its start (`test_scenario.py`, `capture.tests.rs`)
- `shift` and `space` can be held. [`test_the_jump_and_run_keys_can_be_held`, both files]
- A `start` is read and becomes `--start <space>`; one that isn't a snake_case name is
  refused; a scenario without one starts as before.
  [`test_a_start_is_read_and_becomes_a_start_argument`, `test_a_bad_start_is_refused`,
  `test_a_scenario_without_inputs_or_clip_is_read_as_before`]
- The repository's scenarios, the trench's among them, are valid.
  [`test_the_repositorys_scenarios_are_valid`]

Done when a PR's showcase comment shows the trench's stills and clip with the figure across.
