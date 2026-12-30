#!/usr/bin/env python3
"""A sideways stroke of two fingers over a web view (docs/web-view.md, "A sideways stroke"), with the stand-in
engine in test/app/webStrokes.tsx, a view in a row that scrolls sideways. The stand-in's title is its pid and the
number of steps it took.

- `free`: a page with no use for the stroke is given its first movement and no more, and the row scrolls;
- `kept`: a page that keeps it takes the whole stroke, and the row stays;
- `upright`: an upright stroke is the page's whatever it says of sideways ones;
- `unwatched`: a view that did not ask keeps every stroke, as before.

    python3 packages/web/test/web_strokes.py   # Linux, after building test/app/webStrokes.tsx

Exit status: the number of failures."""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, wait_for  # noqa: E402
from kitapp import App, centre, find, pointer  # noqa: E402
from reading import out  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "webStrokes.mjs")
ENGINE = os.environ.get("KIT_WEB_ENGINE") or os.path.join(KIT, "target", "release", "kit-web-stand-in")
# Each movement of a stroke, and how many: a stroke of 120 points.
STEP, MOVES = 20, 6


def steps(a):
    said = (out(a, "title") or "").split(" ")
    return int(said[1]) if len(said) == 2 and all(w.isdigit() for w in said) else None


def place(a):
    return find(a.tree(), "page")["bounds"][0]


def stroke(a, dx, dy):
    """A stroke of two fingers over the page. Positive goes on to the right and down, as a scroll does."""
    a.inspect.idle(5)
    x, y = centre(a, "page")
    pointer("move", int(x), int(y))
    time.sleep(0.2)
    before = place(a), steps(a)
    pointer("swipe2", dx, dy, MOVES, 16)
    time.sleep(1.0)
    a.inspect.idle(5)
    after = place(a), steps(a)
    return before[0] - after[0], after[1] - before[1]


def main():
    cwd = tempfile.mkdtemp(prefix="web-strokes-")
    a = App(bundle=BUNDLE, size="760x420", painter="shipped", cwd=cwd, env={"KIT_WEB_ENGINE": ENGINE, "KIT_WEB_DATA": None})
    a.wait_first_frame()
    a.wait_sockets()
    check("strokes.loads", wait_for(lambda: steps(a) == 0), out(a, "title"))
    # The stand-in takes a step for each movement it is given: the start that moves nothing, the first movement
    # that it is asked about, and the end of the stroke as far as it goes there.
    moved, took = stroke(a, STEP, 0)
    check("strokes.free", moved > 40 and 1 <= took <= 3, (moved, took))
    moved, took = stroke(a, -STEP, 0)
    check("strokes.back", moved < -40 and 1 <= took <= 3, (moved, took))
    moved, took = stroke(a, 0, STEP)
    check("strokes.upright", moved == 0 and took >= MOVES, (moved, took))
    click(a, "keeps")
    check("strokes.loads-keeps", wait_for(lambda: steps(a) is not None and a.inspect.idle(5)), out(a, "title"))
    moved, took = stroke(a, STEP, 0)
    check("strokes.kept", moved == 0 and took >= MOVES, (moved, took))
    click(a, "watch")
    a.inspect.idle(5)
    moved, took = stroke(a, STEP, 0)
    check("strokes.unwatched", moved == 0 and took >= MOVES, (moved, took))
    a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
