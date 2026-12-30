#!/usr/bin/env python3
"""A window that has rested shows its picture, on macOS (T2749; rest_pictures.py is Linux's).

test/app/restPictures.tsx, a column that scrolls. A pointer moved over bare room, more than the
renderer's two seconds of rest, and another such move: the frame of that move drew from the last
frame's instances, after the rest had freed their pictures, and the picture was gone from the screen.
The screen is read with `screencapture`, inside the large picture's box.

The pointer is posted through the system (mac_input.py); what cannot be asked is UNJUDGED.

    KIT_ADDON=… python3 packages/components/test/rest_pictures_mac.py   # after building the bundle"""
import os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import Stopped, find, main  # noqa: E402
from png import read  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "restPictures.mjs")
# Two places in the window where there is nothing, in points of its content.
BARE = ((420, 110), (440, 230))
# Longer than the renderer's two seconds.
REST_S = 3.5


def ask(window, verdict):
    left, top, w, h = find(window.app.tree(), "large")["bounds"]

    def point(x, y):
        at = window.on_screen(x, y)
        window.post("move", *at)
        time.sleep(0.7)

    def painted():
        """The share of the picture's box, as the screen has it, that is its red or its blue."""
        x, y = window.on_screen(left + 4, top + 4)
        with tempfile.TemporaryDirectory() as work:
            path = os.path.join(work, "box.png")
            done = subprocess.run(["screencapture", "-x", f"-R{x},{y},{w - 8},{h - 8}", path], capture_output=True, text=True, timeout=30)
            if done.returncode != 0 or not os.path.exists(path):
                raise Stopped("the screen cannot be read", {"screencapture": done.stderr.strip()[-300:]})
            rows = read(path)[2]
        pixels = [p for row in rows[::8] for p in row[::8]]
        return round(sum(abs(p[0] - p[2]) > 60 for p in pixels) / len(pixels), 2)

    point(*BARE[0])
    before = painted()
    if before < 0.9:
        raise Stopped("the picture is not read from the screen", {"painted": before})
    time.sleep(REST_S)
    point(*BARE[1])
    after = painted()
    verdict("painted-after-a-rest", after > 0.9, {"before": before, "after": after})


if __name__ == "__main__":
    sys.exit(main("os.mac.rest-pictures", ["painted-after-a-rest"], BUNDLE, "480x360", ask))
