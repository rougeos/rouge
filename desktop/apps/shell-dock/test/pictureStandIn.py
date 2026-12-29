#!/usr/bin/env python3
"""In the place of the image's picture helper (os/docs/picture-helper.md), which is on no machine that runs
these checks: the open file it is given, a PNG with 8 bits a channel and no interlacing, at the size asked
for, by the helper's own answer. Any other file is `unsupported`, and half a PNG is `damaged`."""
import json, os, sys

sys.path.insert(0, os.path.join(os.path.dirname(os.path.realpath(__file__)), "..", "..", "..", "..", "kit", "tests", "lib"))
from pixels import png_rows  # noqa: E402


def fail(word):
    print(json.dumps({"protocol": 1, "error": word}), flush=True)
    sys.exit(1)


size = os.fstat(0).st_size
data = os.pread(0, size, 0)
if data[:8] != b"\x89PNG\r\n\x1a\n":
    fail("unsupported")
try:
    rows = png_rows(data)
    assert rows
except Exception:
    fail("damaged")
width, height = len(rows[0]) // 4, len(rows)
box = [int(side) for side in sys.argv[sys.argv.index("--fit") + 1].split("x")]
scale = min(1, box[0] / width, box[1] / height)
w, h = max(1, round(width * scale)), max(1, round(height * scale))
print(json.dumps({"protocol": 1, "kind": "png", "original": {"width": width, "height": height, "unit": "pixels"}, "pages": 1, "page": 1, "width": w, "height": h, "color": "srgb"}), flush=True)
out = bytearray()
for y in range(h):
    row = rows[y * height // h]
    for x in range(w):
        at = x * width // w * 4
        out += row[at:at + 4]
sys.stdout.buffer.write(out)
