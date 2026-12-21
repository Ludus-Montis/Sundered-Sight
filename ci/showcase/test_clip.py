"""Spec 0006 R5: a clip's frames become a VP9 WebM, like Abhelm's showcase.

ffmpeg is replaced by a small script that logs its arguments, one line a call, and writes
its output file: 6 MiB when the frames' folder names `big` and the call has `-crf`, else a
few bytes. A folder naming `broken` makes it exit non-zero.

Run: python3 -m unittest discover -s ci/showcase -p 'test_*.py'
"""

import importlib.util
import json
import stat
import sys
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("clip", Path(__file__).with_name("clip.py"))
clip = importlib.util.module_from_spec(spec)
spec.loader.exec_module(clip)

FAKE_FFMPEG = f"""#!{sys.executable}
import json, sys
from pathlib import Path
args = sys.argv[1:]
with open(Path(__file__).with_name("calls.log"), "a", encoding="utf-8") as log:
    log.write(json.dumps(args) + "\\n")
frames = args[args.index("-i") + 1]
if "broken" in frames:
    sys.exit(1)
big = "big" in frames and "-crf" in args
Path(args[-1]).write_bytes(b"x" * (6 * 1024 * 1024 if big else 10))
"""


def frames(folder, count):
    folder.mkdir(parents=True)
    for i in range(count):
        (folder / f"frame{i:06d}.png").write_bytes(b"png")
    return folder


class ClipTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.ffmpeg = self.root / "ffmpeg"
        self.ffmpeg.write_text(FAKE_FFMPEG, encoding="utf-8")
        self.ffmpeg.chmod(self.ffmpeg.stat().st_mode | stat.S_IEXEC)
        self.out = self.root / "pr7-abc1234-walk.webm"

    def calls(self):
        log = self.root / "calls.log"
        if not log.is_file():
            return []
        return [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]

    def test_the_frames_become_a_vp9_webm_at_thirty_frames_a_second(self):
        folder = frames(self.root / "walk-clip", 300)
        self.assertIsNone(clip.encode(folder, self.out, ffmpeg=self.ffmpeg))
        self.assertTrue(self.out.is_file())
        (call,) = self.calls()
        def value(flag):
            return call[call.index(flag) + 1]
        self.assertEqual(value("-framerate"), "30")
        self.assertEqual(value("-i"), str(folder / "frame%06d.png"))
        self.assertEqual(value("-c:v"), "libvpx-vp9")
        self.assertEqual(value("-crf"), "36")
        self.assertEqual(value("-pix_fmt"), "yuv420p")
        self.assertEqual(call[-1], str(self.out))

    def test_a_clip_over_five_megabytes_is_encoded_again_to_fit(self):
        folder = frames(self.root / "big-clip", 300)
        self.assertIsNone(clip.encode(folder, self.out, ffmpeg=self.ffmpeg))
        first, again = self.calls()
        self.assertIn("-crf", first)
        self.assertNotIn("-crf", again)
        # 90% of 5 MiB, in bits, over 300 frames at 30 a second (10 s).
        rate = str(5 * 1024 * 1024 * 8 * 9 // 10 // 10)
        self.assertEqual(again[again.index("-b:v") + 1], rate)
        self.assertEqual(again[again.index("-maxrate") + 1], rate)
        self.assertLessEqual(self.out.stat().st_size, clip.MAX_BYTES)

    def test_a_failed_encode_gives_the_reason(self):
        folder = frames(self.root / "broken-clip", 3)
        reason = clip.encode(folder, self.out, ffmpeg=self.ffmpeg)
        self.assertIn("ffmpeg", reason or "")
        reason = clip.encode(folder, self.out, ffmpeg=self.root / "no-such-ffmpeg")
        self.assertIn("ffmpeg", reason or "")


if __name__ == "__main__":
    unittest.main()
