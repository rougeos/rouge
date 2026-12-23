#!/usr/bin/env python3
"""CutTextTooltip changes nothing in the layout around it (T957). It is an element of its own around
the names, and it used to take a share of its parent's room: in a parent that takes its size from its
content there is none to share, and a panel of names was as high as its heading alone.

test/app/cutTextLayout.tsx draws each case with the control and without it, in boxes sized by their
content, in height and in width, then two of them in a Popover, which is laid out apart from the page.

- `ct.<case>`, `ct.pop-<case>`: the two are the same picture, of the same size, and there is text in it.
- `ct.tip`, `ct.pop-tip`: the control is there: resting on a cut name shows the whole of it.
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


def compare(a, cases):
    """The two pictures of each case, and the sizes of its boxes."""
    tree = a.tree()
    for case in cases:
        nodes = [find(tree, id) for id in (f"ct-{case}", f"ct-{case}-plain")]
        size, plain = (n and n["bounds"][2:] for n in nodes)
        if not size or not plain:
            check(f"ct.{case}", False, {"size": size, "without": plain})
            continue
        one, other = (T.picture(a, id, "light") for id in (f"ct-{case}", f"ct-{case}-plain"))
        off = T.differing(one, other)
        check(f"ct.{case}", size == plain and off == 0 and T.is_inked(other), {"size": size, "without": plain, "pixels_differing": off})


def rest(a, name, tip, id):
    """Rests the pointer on the cut name `id`: the tooltip `tip` shows the whole of it."""
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    time.sleep(1.3)
    shown = T.tip(a, tip)
    check(name, shown == T.TWO, shown)


def main():
    os.makedirs(T.SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "cutTextLayout.mjs"), size="720x640")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        a.inspect.snapshot(os.path.join(T.SHOTS, "page.png"))
        compare(a, CASES)
        rest(a, "ct.tip", "ct-height-names-tip", "ct-height-text")
        x, y = centre(a, "ct-popovers")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.8)
        a.inspect.idle(5)
        a.inspect.snapshot(os.path.join(T.SHOTS, "popovers.png"))
        compare(a, ("pop-grid", "pop-list"))
        rest(a, "ct.pop-tip", "ct-pop-grid-names-tip", "ct-pop-grid-names-0")
        pointer("move", 5, 5)
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
