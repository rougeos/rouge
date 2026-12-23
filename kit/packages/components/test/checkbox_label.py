#!/usr/bin/env python3
"""A checkbox's label that is too long for its row (T870), in test/app/checkboxLabel.tsx: it wraps, so
that what a person agrees to is never cut. A switch's and a radio's rows are held to the same.

- `.one-line.*`: a one-line label keeps its size's height, and the box is centred in it.
- `.sized-to-content`: a short label in a row as wide as its content stays on one line, at each size.
- `.wraps.*`: a long one's row is taller by whole lines of its size, stays within its column, and has
  the whole label as its name; the box is where a one-line row has it.
- `.no-ink-outside`: also with a word longer than the line, nothing is drawn right of the column.
- `.last-line-pressed.*`: a click on the label's last line turns the box, or the switch, over; Space
  turns it back.

Linux, in the headless session: python3 checkbox_label.py. Exit status: the number of failures."""
import os, sys

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from behaviour import focused  # noqa: E402

# Height of a one-line row and of a line of its text, by size (scale.ts).
SIZES = {"small": (20, 15), "regular": (24, 16), "large": (28, 17)}
NEAR = 0.6


def near(a, b):
    return abs(a - b) <= NEAR


def row(a, t, id, mark="box"):
    n = find(t, id)
    # The mark is part of its row, so it is not in the tree: its place is asked as drawn.
    b, m = n["bounds"], a.inspect.drawn(f"{id}-{mark}")["bounds"]
    # The row's height, and where its box's middle is below its top.
    return n, b, round(b[3], 2), round(m[1] + m[3] / 2 - b[1], 2)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "checkboxLabel.mjs"), size="1900x800")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        a.inspect.call("appearance", dark=False)
        t = a.tree()
        for size, (height, _) in SIZES.items():
            _, _, h, middle = row(a, t, f"one-{size}")
            _, _, h2, middle2 = row(a, t, f"switch-one-{size}", "track")
            check(f"checkbox-label.one-line.{size}", near(h, height) and near(middle, height / 2) and near(h2, height) and near(middle2, height / 2),
                  {"height": [h, h2], "mark_middle": [middle, middle2], "want": [height, height / 2]})
        heights = {f"{size}-{i}": round(find(t, f"hug-{size}-{i}")["bounds"][3], 2) for size in SIZES for i in range(15)}
        tall = {k: v for k, v in heights.items() if not near(v, SIZES[k.split("-")[0]][0])}
        check("checkbox-label.sized-to-content", not tall, {"rows": len(heights), "taller": tall})

        column = a.inspect.drawn("column")["bounds"]
        right = column[0] + column[2]
        long = [("agree", "large", "box"), ("english-large", "large", "box"), ("word", "large", "box"),
                ("switch", "large", "track"), ("switch-word", "large", "track"), ("radio-long", "large", "circle"), ("radio-word", "large", "circle")]
        for id, size, mark in long:
            height, line = SIZES[size]
            n, b, h, middle = row(a, t, id, mark)
            lines = (h - height) / line
            check(f"checkbox-label.wraps.{id}", lines > 0.9 and near(lines * line, round(lines) * line) and near(middle, height / 2)
                  and b[0] + b[2] <= right + NEAR and len(n.get("label") or "") > 55,
                  {"height": h, "more_lines": round(lines, 2), "mark_middle": middle, "right_of_column": round(b[0] + b[2] - right, 2), "name": n.get("label")})

        path = os.path.join(RUN, "checkbox-label.png")
        a.inspect.snapshot(path)
        im = Image.open(path).convert("RGB")
        scale = im.width / t["bounds"][2]
        gap = im.crop([int(v * scale) for v in (right + 2, column[1], right + 28, column[1] + column[3])])
        colors = len(gap.getcolors(gap.width * gap.height))
        check("checkbox-label.no-ink-outside", colors == 1, {"colors": colors})

        o = window_rect(a.p.pid)
        for id in ("agree", "switch"):
            b = find(t, id)["bounds"]
            on = lambda: "checked" in (find(a.tree(), id).get("states") or [])
            was = on()
            pointer("move", int(o["x"] + b[0] + 60), int(o["y"] + b[1] + b[3] - 10))
            pointer("click")
            wait_for(lambda: on() != was)
            clicked = on()
            key("Tab", "shift+Tab")
            at = focused(a)
            key("space")
            wait_for(lambda: on() == was)
            check(f"checkbox-label.last-line-pressed.{id}", clicked != was and at == [id] and on() == was,
                  {"before": was, "clicked": clicked, "focused": at, "space": on()})
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
