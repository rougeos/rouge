#!/usr/bin/env python3
"""CutTextTooltip changes nothing in the layout around it (T957). It is an element of its own around
the names, and it used to take a share of its parent's room (`grow`), its own size counting as none.
A popover of names was then as high as its heading alone, and a name beside another text in a row had
no width.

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


def seen(a, id):
    """The size of the box `id`, and its picture; None and None when it is not there."""
    n = find(a.tree(), id)
    return (n["bounds"][2:], T.picture(a, id, "light")) if n else (None, None)


def compare(case, box, plain):
    """`box` with the control and `plain` without it, each as `seen` gives it."""
    off = T.differing(box[1], plain[1]) if box[1] and plain[1] else None
    check(f"ct.{case}", off == 0 and box[0] == plain[0] and T.is_inked(plain[1]), {"size": box[0], "without": plain[0], "pixels_differing": off})


def press(x, y):
    pointer("move", int(x), int(y))
    pointer("click")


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
        for case in CASES:
            compare(case, seen(a, f"ct-{case}"), seen(a, f"ct-{case}-plain"))
        rest(a, "ct.tip", "ct-height-names-tip", "ct-height-text")
        # Of the page, and not under a popover: in the window, whose place on the screen is its own.
        button, away = centre(a, "ct-open"), centre(a, "ct-fits")
        for case in ("pop-grid", "pop-list"):
            boxes = {}
            for id in (f"ct-{case}-plain", f"ct-{case}"):
                press(*button)
                time.sleep(0.6)
                a.inspect.idle(5)
                a.inspect.snapshot(os.path.join(T.SHOTS, f"{id}-page.png"))
                boxes[id] = seen(a, id)
                if id == "ct-pop-grid":
                    rest(a, "ct.pop-tip", "ct-pop-grid-names-tip", "ct-pop-grid-names-0")
                press(*away)  # which closes it
                time.sleep(0.4)
            compare(case, boxes[f"ct-{case}"], boxes[f"ct-{case}-plain"])
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
