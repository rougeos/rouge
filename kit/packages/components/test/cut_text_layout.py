#!/usr/bin/env python3
"""CutTextTooltip changes nothing in the layout around it (T957). It is an element of its own around
the names, and it used to take a share of its parent's room: in a parent that takes its size from its
content there is none to share, and a panel of names was as high as its heading alone.

test/app/cutTextLayout.tsx draws each case with the control and without it, in boxes sized by their
content, in height and in width.

- `ct.<case>`: the two are the same picture, of the same size, and there is text in it.
- `ct.tip`: the control is there: resting on a cut name shows the whole of it.
How Table and List, which fill their room, show a cut name is truncate_middle.py's.
Linux, in the headless session (tests/lib/session.sh). Pictures: tests/results/cut-text-layout/.
  python3 cut_text_layout.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import truncate_middle as T  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from behaviour import check, failures  # noqa: E402

T.SHOTS = os.path.join(T.KIT, "tests", "results", "cut-text-layout")
CASES = ("height", "lines", "width", "fits", "row", "grid", "list")


def main():
    os.makedirs(T.SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "cutTextLayout.mjs"), size="720x640")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        a.inspect.snapshot(os.path.join(T.SHOTS, "page.png"))
        for case in CASES:
            size, plain = (find(tree, id)["bounds"][2:] for id in (f"ct-{case}", f"ct-{case}-plain"))
            one, other = (T.picture(a, id, "light") for id in (f"ct-{case}", f"ct-{case}-plain"))
            off = T.differing(one, other)
            check(f"ct.{case}", size == plain and off == 0 and T.is_inked(other), {"size": size, "without": plain, "pixels_differing": off})
        x, y = centre(a, "ct-height-text")
        pointer("move", int(x), int(y))
        time.sleep(1.3)
        shown = T.tip(a, "ct-height-names-tip")
        pointer("move", 5, 5)
        check("ct.tip", shown == T.TWO, shown)
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
