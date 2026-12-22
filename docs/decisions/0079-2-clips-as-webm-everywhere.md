# Decision 0079-2: Clips are VP9 WebM, shown wherever stills are

- **Status:** accepted
- **Date:** 2026-12-21
- **Supersedes:** none

## Decision
1. **Format, as Abhelm does.** The spike saves a clip's frames as PNG, at the window's
   1280×720. ffmpeg in the showcase job encodes them as VP9 WebM (`-crf 36`, `yuv420p`)
   at 30 frames a second, one frame a tick, so the clip plays in real time. A clip over
   5 MB is encoded again at a bit rate that fits 90% of 5 MB. A clip is at most 600 frames
   (20 s).
2. **Where.** Everywhere stills go (Decision 0019, point 4, and 0042): the PR comment,
   as a link under the stills, because a comment made through the API can't embed a video;
   the `showcase-prs` and `showcase-main` pre-releases; a release's assets, as
   `showcase-<scenario>.webm`; and the site, as a `<video>` with the first still as its
   poster.
3. **How long.** The stills' rules: a PR keeps only its latest capture's clip; a release
   keeps its clip as long as the release. The frames are never uploaded.

## Rationale
The owner asked for the video Abhelm made. Abhelm's showcase encodes its screens with
ffmpeg as VP9 WebM, re-encodes over 5 MB, links the clip from the PR comment and plays it
on its site. Flat tiles compress well in VP9, so a 10 s clip at full size stays small.
Showing the clip wherever the stills are keeps one rule for where a capture goes.

## Alternatives

| Option | Reason rejected |
|---|---|
| GIF | Embeds inline in comments, but has 256 colours, is larger, and isn't what Abhelm did |
| Animated WebP | Embeds inline, but some viewers show only its first frame; not what Abhelm did |
| MP4 plus a GIF preview | Two encodes and two files a clip, for a preview that only the comment needs |
| Clips on PRs only | Versions on the site would show stills but not how the game moves |

## Consequences
- The showcase job installs ffmpeg.
- `keep_stills.sh` keeps clips beside stills.
- The PR comment can't play the clip in place; a reader follows the link.
