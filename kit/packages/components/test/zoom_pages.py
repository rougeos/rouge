#!/usr/bin/env python3
"""A column of pages of mixed shapes in a zoom view at the fit of its width, moved about with real
keys (T2816; test/app/zoomPages.tsx). What the view tells and the window's own pixels say:

  - it opens with the width fitted, at the top;
  - `moveTo` brings a page to the top at the zoom there is, held at the column's end, and
    `onMoved` tells the way there frame by frame and ends where `onSettled` does;
  - a sidebar that opens or closes midway through changes the scale and leaves the point at the
    top of the view at the top;
  - a page above the view that gets another height (`parts`) moves nothing in view;
  - zoomed in, a move to a page keeps the zoom.

Linux, in the headless session (tests/lib/session.sh).
  python3 zoom_pages.py"""
import os, shutil, sys, tempfile, time
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key, wait_for  # noqa: E402
from reading import bounds  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "zoom_pages.mjs")
RED, BLUE, GREEN, YELLOW = (0xc0, 0x30, 0x30), (0x30, 0x50, 0xc0), (0x30, 0xa0, 0x40), (0xc0, 0xa0, 0x30)
# Where the pages begin, at 100% (the app's HEIGHTS and GAP).
SECOND, THIRD, FOURTH, END = 458, 1366, 1974, 2774


def told(a, id):
    n = find(a.tree(), id) or {}
    return (n.get("label") or n.get("text") or "").split()


def rest(a):
    """(zoom, scale, x, y, width) as the view told it at rest."""
    t = told(a, "rest")
    return (t[0], float(t[1]), int(t[2]), int(t[3]), int(t[4])) if len(t) == 5 else None


def at_rest(a, y, scale=None):
    """The last told, once it has this `y` (and `scale`)."""
    def is_there():
        r = rest(a)
        return r if r and abs(r[3] - y) <= 1 and (scale is None or abs(r[1] - scale) < 0.002) else None
    return wait_for(is_there, 20) or rest(a)


def top_color(a, work):
    """The color just under the view's top edge, from the window's pixels."""
    b = bounds(a, "place")
    path = os.path.join(work, "shot.png")
    a.inspect.call("snapshot", path=path, rect=[int(b[0]), int(b[1]), int(b[2]), int(b[3])])
    im = Image.open(path).convert("RGB")
    return im.getpixel((im.width // 2, 6))


def shows(a, work, name, color):
    seen = wait_for(lambda: max(abs(c - w) for c, w in zip(top_color(a, work), color)) <= 6, 10)
    check(name, seen, top_color(a, work))


def run(a, work):
    first = at_rest(a, 0)
    width = bounds(a, "place")[2]
    fitted = width / 600
    check("zoom.pages.opens with the width fitted, at the top",
          first and first[0] == "fit-width" and abs(first[1] - fitted) < 0.002 and first[2:] == (0, 0, 600), (first, fitted))
    shows(a, work, "zoom.pages.the first page is at the top", RED)

    before = int((told(a, "moved") or ["0"])[0])
    key("2")
    r = at_rest(a, SECOND)
    check("zoom.pages.a move brings the second page to the top at the fit of the width", r and r[0] == "fit-width" and abs(r[3] - SECOND) <= 1, r)
    shows(a, work, "zoom.pages.the second page is drawn at the top", BLUE)
    m = told(a, "moved")
    check("zoom.pages.the way is told while it moves, and ends where it rests",
          len(m) == 3 and int(m[0]) - before >= 4 and abs(int(m[2]) - SECOND) <= 1, (before, m))

    key("m")
    middle = at_rest(a, SECOND + 300)
    check("zoom.pages.a move comes to the middle of a page", middle and abs(middle[3] - SECOND - 300) <= 1, middle)
    key("s")
    narrow = bounds(a, "place")[2]
    r = at_rest(a, SECOND + 300, narrow / 600)
    check("zoom.pages.a sidebar that opens midway fits the new width and keeps what is at the top",
          narrow < width - 50 and r and r[0] == "fit-width" and abs(r[1] - narrow / 600) < 0.002 and abs(r[3] - SECOND - 300) <= 1, (r, narrow))
    shows(a, work, "zoom.pages.the second page is still drawn at the top beside the sidebar", BLUE)
    key("s")
    r = at_rest(a, SECOND + 300, fitted)
    check("zoom.pages.and so it does when the sidebar closes", r and abs(r[3] - SECOND - 300) <= 1 and abs(r[1] - fitted) < 0.002, r)

    key("3")
    at_rest(a, THIRD)
    key("g")
    r = at_rest(a, THIRD + 300)
    check("zoom.pages.a page above that grows moves nothing in view", r and abs(r[3] - THIRD - 300) <= 1 and r[0] == "fit-width", r)
    shows(a, work, "zoom.pages.the third page is still drawn at the top", GREEN)
    key("g")
    r = at_rest(a, THIRD)
    check("zoom.pages.nor when it shrinks back", r and abs(r[3] - THIRD) <= 1, r)
    shows(a, work, "zoom.pages.the third page is drawn at the top after it", GREEN)

    key("z")
    zoomed = wait_for(lambda: (rest(a) or (0, 0))[1] == 1.5 and rest(a), 20)
    check("zoom.pages.zoomed in", zoomed, rest(a))
    key("4")
    r = at_rest(a, FOURTH)
    check("zoom.pages.a move to a page keeps the zoom", r and r[0] == "1.5" and r[1] == 1.5 and abs(r[3] - FOURTH) <= 1, r)
    shows(a, work, "zoom.pages.the fourth page is drawn at the top", YELLOW)
    key("e")
    end = END - bounds(a, "place")[3] / 1.5
    r = at_rest(a, end)
    check("zoom.pages.a move past the end stops at the end", r and abs(r[3] - end) <= 1, (r, end))


def main():
    work = tempfile.mkdtemp(prefix="zoom-pages-")
    a = App(bundle=BUNDLE, size="360x460", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        time.sleep(0.5)
        run(a, work)
    finally:
        a.stop()
        shutil.rmtree(work, ignore_errors=True)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
