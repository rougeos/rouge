#!/usr/bin/env python3
"""Where a notice's words stand (T1889), read from pictures of app/noticeSide.tsx: the app's
name, the title and every line of the body begin at one side, in Hebrew and Arabic as in English.

- `notice-side.<id>`, `....column.<id>`: every line of the card begins where its text column does.
- `notice-side.order`: a Hebrew sentence's full stop stays at its left end.
- `notice-side.cut-with-an-ellipsis`: a Hebrew body too long for its card ends, at the left, in an
  ellipsis.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/notice-side/.
  python3 ../desktop/apps/shell-notices/test/card_side.py   (from kit/)"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "notice-side")
CARDS = ("latin", "short", "long", "cut", "arabic", "mixed", "lines")
# The card's width, and a point left of where its texts start.
WIDTH, LEFT = 360, 12


def picture(a, id):
    p = os.path.join(SHOTS, f"{id}.png")
    a.inspect.call("snapshot", path=p, id=id)
    return C.read_png(p)


def lines(pic, scale, left, edge):
    """The lines of text in the picture, top to bottom: each its ink's pixels, as (x, y) pairs. `edge`
    points are left out all around and `left` at the start; marks alone (dots, accents) are no line."""
    w, h, rows = pic
    ground = rows[h // 2][int(4 * scale)]
    out, band = [], []
    for y in range(int(edge * scale), h - int(edge * scale)):
        ink = [(x, y) for x in range(int(left * scale), w - int(edge * scale))
               if max(abs(rows[y][x][i] - ground[i]) for i in range(3)) > 60]
        if ink:
            band += ink
        elif band:
            out, band = out + [band], []
    if band:
        out.append(band)
    return [b for b in out if b[-1][1] - b[0][1] >= 6 * scale]


def first_mark(band, scale):
    """The height of the line's first mark, the columns of ink that touch, in points: a full stop or
    an ellipsis is small, a letter or a figure is not."""
    columns = {x for x, _ in band}
    end = min(columns)
    while end + 1 in columns:
        end += 1
    ys = [y for x, y in band if x <= end]
    return (max(ys) - min(ys) + 1) / scale


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "noticeSide.mjs"), size="1100x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        scale = picture(a, "ns-latin")[0] / WIDTH
        for what, prefix in (("", "ns-"), ("column.", "ns-col-")):
            for id in CARDS:
                got = lines(picture(a, prefix + id), scale, LEFT, 6)
                starts = [round(min(x for x, _ in b) / scale, 1) for b in got]
                # The first line is the app's name, in Latin letters on every card.
                check(f"notice-side.{what}{id}", len(got) >= 3 and all(abs(x - starts[0]) <= 3 for x in starts), {"lines begin at": starts})
        # The last line of the short card is its body, a sentence: its full stop is at its left.
        mark = first_mark(lines(picture(a, "ns-short"), scale, LEFT, 6)[-1], scale)
        check("notice-side.order", mark <= 4, {"first mark's height": mark})
        mark = first_mark(lines(picture(a, "ns-cut"), scale, LEFT, 6)[-1], scale)
        check("notice-side.cut-with-an-ellipsis", mark <= 4, {"first mark's height": mark})
        a.inspect.snapshot(os.path.join(SHOTS, "window.png"))
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
