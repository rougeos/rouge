#!/usr/bin/env python3
"""A window frame's title uses the free room of a narrow window before it is cut (T2024;
windowTitleRow.tsx), read from the inspect tree of test/app/titleRoom.tsx. The room begins 12
after the controls (77 from the window's start; with the controls at the end it ends 77 before the
window's end) and reaches to 12 before the other end. A title is centered in the window while it
fits so, then moved toward the end away from the controls, and only then cut.

- `tr.<window>`: where the title begins and how wide it is, in points from the window's start.
  `emoji-W` and `documents-W` are windows W wide with that title; `long-W` with a title of 221
  points (315 holds it whole and moved, 200 cuts it, 480 centers it); `end-W` have their controls
  at the end; `own-W` is an app's own window, which has no controls here: nothing is kept for them,
  its room begins 13 in and a title that fits is centered in the window.
Linux, in the headless session (tests/lib/session.sh).
  python3 title_room.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402

TITLES = {"emoji": "Emoji", "documents": "Documents", "long": "Quarterly planning notes for review"}


def title_in(tree, id, title):
    """The title's (start, width) in the window `id`, from the window's start; None if not there."""
    window = find(tree, id)

    def walk(n):
        if n.get("role") == "text" and n.get("label") == title:
            return n
        return next((r for r in map(walk, n.get("children", [])) if r), None)
    text = window and walk(window)
    return (text["bounds"][0] - window["bounds"][0], text["bounds"][2], window["bounds"][2]) if text else None


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "titleRoom.mjs"), size="1000x560")
    try:
        a.wait_sockets()
        a.wait_first_frame()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        # A title's own width, from a window with room for it.
        natural = {}
        for name, id in (("emoji", "emoji-400"), ("documents", "documents-400"), ("long", "long-480")):
            got = title_in(tree, id, TITLES[name])
            natural[name] = got[1] if got else 0
            print(f"REPORT tr.natural.{name}: {natural[name]}")
        check("tr.titles", 25 < natural["emoji"] < 45 and 60 < natural["documents"] < 80 and 200 < natural["long"] < 240, natural)
        ids = [f"{n}-{w}" for n in ("emoji", "documents") for w in (160, 200, 300, 400)] + ["long-200", "long-315", "long-480", "end-160", "end-200", "end-400", "own-160", "own-400"]
        for id in ids:
            kind, w = id.rsplit("-", 1)
            w = int(w)
            name = kind if kind in TITLES else "documents"
            t = natural[name]
            if kind == "end":
                width = min(t, w - 89)
                x = max(12, min((w - t - 1) / 2, w - 77 - t))
            elif kind == "own":
                width = min(t, w - 25)
                x = max(13, (w - t + 1) / 2)
            else:
                width = min(t, w - 89)
                x = max(77, (w - t + 1) / 2)
            got = title_in(tree, id, TITLES[name])
            check(f"tr.{id}", bool(got) and got[2] == w and abs(got[0] - x) <= 1 and abs(got[1] - width) <= 1,
                  {"begins, wide, window": got, "expected": (x, width)})
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
