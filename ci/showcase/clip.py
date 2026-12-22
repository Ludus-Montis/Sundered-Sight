"""A scenario's clip (spec 0007, Decision 0079-2): the spike's frames as a VP9 WebM.

Like Abhelm's showcase: ffmpeg encodes `<frames-dir>/frame%06d.png` at 30 frames a second
(one a tick, so the clip plays in real time) with `-crf 36`; a clip over 5 MiB is encoded
again at a bit rate that fits 90% of 5 MiB over its length.
"""

import subprocess
from pathlib import Path

RATE = 30
CRF = "36"
MAX_BYTES = 5 * 1024 * 1024
FRAME_PATTERN = "frame%06d.png"


def _command(ffmpeg, frames_dir, out_path, quality):
    return [str(ffmpeg), "-nostdin", "-loglevel", "error", "-y",
            "-framerate", str(RATE), "-i", str(Path(frames_dir) / FRAME_PATTERN),
            "-c:v", "libvpx-vp9", *quality, "-row-mt", "1", "-pix_fmt", "yuv420p",
            str(out_path)]


def _run(command):
    """The reason ffmpeg failed, or None."""
    try:
        finished = subprocess.run(command, check=False)
    except OSError as error:
        return f"ffmpeg didn't start: {error}"
    if finished.returncode != 0:
        return f"ffmpeg exited with code {finished.returncode}"
    if not Path(command[-1]).is_file():
        return "ffmpeg wrote no clip"
    return None


def fitting_bit_rate(frame_count):
    """Bits a second that put 90% of MAX_BYTES over `frame_count` frames."""
    return MAX_BYTES * 8 * 9 // 10 * RATE // max(frame_count, 1)


def encode(frames_dir, out_path, ffmpeg="ffmpeg"):
    """Encodes the frames in `frames_dir` into `out_path`: None, or the reason it failed."""
    reason = _run(_command(ffmpeg, frames_dir, out_path, ["-b:v", "0", "-crf", CRF]))
    if reason or Path(out_path).stat().st_size <= MAX_BYTES:
        return reason
    rate = str(fitting_bit_rate(len(list(Path(frames_dir).glob("frame*.png")))))
    return _run(_command(ffmpeg, frames_dir, out_path, ["-b:v", rate, "-maxrate", rate]))
