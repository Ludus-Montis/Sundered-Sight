---
status: draft
---

# Spec 0006: Showcase clips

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
    { "name": "at-the-wall", "after_frames": 300 }
  ],
  "inputs": [
    { "hold": [], "frames": 30 },
    { "hold": ["d"], "frames": 100 },
    { "hold": ["s"], "frames": 20 },
    { "hold": ["w"], "frames": 140 }
  ],
  "clip": { "from_frame": 1, "frames": 300 }
}
```

- **The clock.** When the spike captures, each frame runs exactly one simulation tick,
  whatever the frame took to render. Frame *n* is tick *n*, and `after_frames` counts ticks
  too, so a clip is the same on CI's software renderer as on a fast machine (Decision
  0079-1). When the spike is played, its clock is real time, as before.
- **`inputs`:** segments in order, back to back from frame 1. Each one holds its keys for
  `frames` frames (a whole number, at least 1), then lets them go. `hold` lists keys the
  spike maps to an intent: `w`, `a`, `s`, `d`, `up`, `down`, `left`, `right`, with no key
  twice; `[]` holds nothing. After the last segment, no key is held. The keys go through
  the same mapping as a player's (`player::intent_from`), so a script survives the step
  where keys become api commands (3a).
- **`clip`:** the frames `from_frame` (at least 1) to `from_frame + frames - 1`, at most 600
  frames (20 s). One clip per scenario, saved as `<prefix><scenario>.webm`.

The script above walks the character at 0.05 m a tick from its spawn point at (2.5, 2.5).
D for 100 ticks takes it east to x = 7.5, up onto the lower step at x = 6. S for 20 ticks
takes it south to y = 1.5, up onto the upper step. W for 140 ticks takes it north, down
both steps and into the north wall at y = 7, where it stands for its last second. The counts
are checked when the first clip is captured, and tuned if the clip shows otherwise.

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
- With any capture argument, after *n* updates of the app the fixed step has run *n* times,
  however much real time passed. [`each_frame_runs_exactly_one_tick_when_capturing`]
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

### R5: The frames become a WebM (`test_clip.py`)
Like Abhelm's showcase, which the owner asked to follow (Decision 0079-2).
- ffmpeg encodes the frames at 30 a second with VP9 (`-crf 36`, `yuv420p`), into
  `<prefix><scenario>.webm`. [`test_the_frames_become_a_vp9_webm_at_thirty_frames_a_second`]
- A clip over 5 MB is encoded again at a bit rate that fits 90% of 5 MB over its length.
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
- `scenarios/the-room.json` holds the inputs and clip above, and a second still,
  `at-the-wall`. [`test_scenario.py`: the check that every scenario in the repository is
  valid, from spec 0005]
- That the clip shows spec 0004's moment is checked by watching it on this spec's PR.

## Out of scope
- Replays of a recorded play session, mouse input, and inputs other than the movement keys.
- Inline video in PR comments (the API can't embed one), GIF previews, and audio.
- Comparing clips between versions.

## Settled with the owner (2026-12-21)
- **Inputs:** held keys over frame counts, with one tick a frame while capturing
  (Decision 0079-1).
- **Format:** as Abhelm did: VP9 WebM through ffmpeg, 30 frames a second, re-encoded under
  5 MB (Decision 0079-2).
- **Where:** everywhere stills go, kept by the stills' rules (Decision 0079-2).
- **A new spec**, 0006, rather than reopening spec 0005.

## Implementation notes (not requirements)
- Bevy's `TimeUpdateStrategy::ManualDuration` with the fixed step's own period
  (`1 / TICKS_PER_SECOND` s) gives one fixed step per update.
- Pressing scripted keys in `ButtonInput<KeyCode>` after Bevy's input system, before
  `FixedUpdate`, leaves `step_world` and `intent_from` unchanged.
- `keep_stills.sh` keeps `<prefix>*.png` and `<prefix>*.webm`; the frames are in a
  subfolder, so its glob never sees them.

## Done when
A PR that changes the game shows the walk's clip linked from its comment, the site plays
it, CI is green, and this spec's status is `green`.
