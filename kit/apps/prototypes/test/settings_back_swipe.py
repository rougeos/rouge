#!/usr/bin/env python3
"""A back swipe over a sideways row that stands at its start goes back a page (T372; owner,
2026-12-31: "Content should also support back gestures, using the overlay mode."). A glide can
leave the row a fraction of a point short of its start, which nobody sees; that is the start too.
In a real window of a session the caller has started (tests/lib/session.sh), the wallpaper row is
scrolled and brought back by strokes that rest before they lift, so that nothing glides and the row
stands exactly where the fingers left it:

    python3 apps/prototypes/test/settings_back_swipe.py <bundle>"""
import os
import sys
import time

KIT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, centre, find, pointer  # noqa: E402
from driving import click  # noqa: E402

FOLDER = os.path.join(KIT, "apps", "prototypes", "settings")
# A point over the first wallpaper row, and the moves of one stroke: 210 points in 14.
ROW = (540, 592)
MOVES = 14
STEP = 15.0


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def main(bundle):
    a = App(bundle=os.path.abspath(bundle), size="980x640", n=0, cwd=FOLDER)
    failed = []
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.8)
        # Where the session put the window: raw pointer positions are the screen's.
        x, y, w, h = find(a.tree(), "settings-nav-back")["bounds"]
        cx, cy = centre(a, "settings-nav-back")
        off = (int(cx - x - w / 2), int(cy - y - h / 2))

        def title():
            return find(a.tree(), "settings-header-title")["label"]

        def stroke(total):
            """Two fingers over the row, `total` points sideways, at rest before they lift."""
            pointer("move", ROW[0] + off[0], ROW[1] + off[1])
            time.sleep(0.2)
            pointer("swipe2", total / MOVES, 0, MOVES, 16, 300)
            time.sleep(1.2)
            return title()

        # A negative `total` is the way back: fingers to the right, which this pointer counts down.
        for short, goes_back in ((0.0, True), (0.7, True), (1.5, True), (30.0, False)):
            # From the account's page, so that a step back is seen in the title.
            click(a, "settings-area-you")
            time.sleep(0.6)
            click(a, "settings-area-look")
            time.sleep(0.6)
            tab = [n for n in walk(a.tree()) if n.get("label") == "Wallpaper"][0]["id"]
            click(a, tab)
            time.sleep(1.0)
            onward = stroke(MOVES * STEP)
            back = stroke(short - MOVES * STEP)
            last = stroke(-MOVES * STEP)
            went = last != "Appearance"
            print("ROW %.1f pt short of its start: onward %s, back %s, then %s" % (short, onward, back, last))
            if onward != "Appearance" or back != "Appearance":
                failed.append("%.1f: the row did not take the first strokes" % short)
            elif went != goes_back:
                failed.append("%.1f: %s" % (short, "the page did not go back" if goes_back else "the page went back"))
    finally:
        a.stop()
    print("FAIL swipe.row-at-start: " + "; ".join(failed) if failed else "PASS swipe.row-at-start")
    return 1 if failed else 0


sys.exit(main(sys.argv[1]))
