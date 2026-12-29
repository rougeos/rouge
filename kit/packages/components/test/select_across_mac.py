#!/usr/bin/env python3
"""Text selected on macOS with a real pointer and copied with Command-C, in test/app/selectAcross.tsx
(T2575). What was copied is pasted into a field and read there. On Linux the same is asked of the
Tasks app (../tools/tasks/test/behaviour.py, `select.across-…`).

- `wrapped`: a drag over all the lines of one paragraph takes them all;
- `down`, `up`: a drag from the first text to the last, and back, takes every text between, a line
  each, and no list marker;
- `part`: from the middle of one text into the middle of another, only the part between;
- `all`: Command-A with something selected takes the whole page;
- `apart`: texts that no element holds as one are selected one at a time.

    python3 packages/components/test/select_across_mac.py   # after building test/app/selectAcross.tsx

Exit status: 1 with a failure, 2 when one could not be judged, else 0."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from mac_input import find, main  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "selectAcross.mjs")
A, C, V = 0, 8, 9  # the keys' codes
APART_S = 0.8  # longer than the time of a double click
WRAP = "These words run on to a second line and then to a third one in here"
PAGE = ["The first text", WRAP, "An item of a list", "The last text"]


def ask(window, verdict):
    def drag(start, end):
        """From a point of one text to a point of another, each `(id, x, y)` as shares of its box."""
        time.sleep(APART_S)
        points = []
        for id, across, down in (start, end):
            x, y, w, h = find(window.app.tree(), id)["bounds"]
            points += window.on_screen(x + w * across, y + h * down)
        window.post("drag", *points)
        time.sleep(0.2)

    def copied():
        window.post("cmdkey", C)
        time.sleep(APART_S)
        window.press("pasted")
        window.post("cmdkey", A)
        window.post("key", 51)  # delete
        window.until(lambda: window.said("pasted"), lambda v: not v)
        window.post("cmdkey", V)
        return window.until(lambda: window.said("pasted"), bool) or ""

    def judge(name, holds):
        got = copied()
        verdict(name, holds(got), {"copied": got})

    drag(("wrap", 0.002, 0.1), ("wrap", 0.99, 0.95))
    judge("wrapped", lambda got: got == WRAP)
    first, last = ("heading", 0.002, 0.3), ("last", 0.99, 0.7)
    drag(first, last)
    judge("down", lambda got: got == "\n".join(PAGE))
    drag(last, first)
    judge("up", lambda got: got == "\n".join(PAGE))
    drag(("heading", 0.2, 0.5), ("item", 0.5, 0.5))
    judge("part", lambda got: len(got.split("\n")) == 3 and PAGE[0].endswith(got.split("\n")[0]) and got.split("\n")[1] == WRAP
          and PAGE[2].startswith(got.split("\n")[2]) and got.split("\n")[0] != PAGE[0] and got.split("\n")[2] != PAGE[2])
    drag(("wrap", 0.1, 0.1), ("wrap", 0.5, 0.1))
    window.post("cmdkey", A)
    judge("all", lambda got: got == "\n".join(PAGE))
    drag(("one", 0.002, 0.3), ("two", 0.99, 0.7))
    judge("apart", lambda got: got == "Alone in its place")


if __name__ == "__main__":
    sys.exit(main("select-across.mac", ("wrapped", "down", "up", "part", "all", "apart"), BUNDLE, "420x420", ask, {"KIT_SYSTEM_MENUS": "0"}))
