#!/usr/bin/env python3
"""Surface elements that take turns in one place (T688; docs/web-view.md), in
test/app/surfaces.tsx: a producer of the checks' own paints each source one color at the size it is
told, so what is on screen says what it was told, and standard error lists it.

- first: each is told its box once, and drawn over all of it;
- swapped, with no box moved: the same element with another source, a new element with the test id
  and the box of the old one, and a new one in a larger box, are each told their box once, as laid
  out, and drawn over all of it;
- a list of the producer's that sticks out on every side is drawn over all of its surface, and nowhere
  else: what is around a surface is the app's;
- back again, after the box was made larger for the second: the first is told the new size, and one
  whose box is as it left it is told nothing;
- a press on a field takes the keyboard from a surface, and it stays there, though the producer gives it up
  a moment later;
- a producer that goes on with pictures that cannot be shown costs one line, not one for each.

Linux, in the headless session, on the GPU painter (a software one there), the only one that draws
surfaces, with the checks' build of the native module (`test-hooks`).

    python3 packages/components/test/surfaces.py"""
import os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from reading import focused, node  # noqa: E402
from driving import click, wait_for  # noqa: E402
from images import near, read_ppm, screenshot_ppm  # noqa: E402
from kitapp import App, RUN  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "surfaces.mjs")
RED, BLUE, GREEN, GRAY = (0xE0, 0x30, 0x30), (0x30, 0x50, 0xE0), (0x30, 0xB0, 0x50), (0xD8, 0xD8, 0xD8)
PLACES = ("source", "element", "larger")


def told(a, source):
    """Every size the source's producer has been told, in points."""
    log = open(a.err_path, errors="replace").read()
    return [int(w) for w, h in re.findall(r"kit: test surface %s told (\d+) by (\d+) at 1\n" % source, log) if w == h]


def seen_at(a):
    """What is on screen now, as the color at a place from a box's corner."""
    a.inspect.idle(5)
    path = os.path.join(RUN, "surfaces.ppm")
    screenshot_ppm(a, path)
    w, _, px = read_ppm(path)

    def at(box, x, y):
        i = (int(box[1] + y) * w + int(box[0] + x)) * 3
        return tuple(px[i:i + 3])
    return at


def judge_list(a):
    at, box = seen_at(a), node(a, "sf-list")["bounds"]
    inside = [at(box, x, y) for x, y in ((6, 6), (93, 6), (50, 50), (6, 93), (93, 93))]
    around = [at(box, x, y) for x, y in ((-3, 50), (102, 50), (50, -3), (50, 102), (-15, -15), (115, 115))]
    check("surfaces.list.on-its-surface", box[2:] == [100, 100] and all(near(c, GREEN) for c in inside), {"box": box, "corners and middle": inside})
    check("surfaces.list.nowhere-else", all(near(c, GRAY) for c in around), {"left, right, above, below, two corners": around})


def judge_focus(a):
    click(a, "sf-late")
    had = wait_for(lambda: focused(a) == ["sf-late"])
    click(a, "sf-field")
    a.inspect.idle(5)
    check("surfaces.focus.stays-where-it-was-put", had and focused(a) == ["sf-field"], (had, focused(a)))


def judge_refused(a):
    log = lambda: open(a.err_path, errors="replace").read()
    went_on = wait_for(lambda: "went on with ten that are refused" in log(), 40)
    lines = [line for line in log().splitlines() if "surface frame" in line]
    check("surfaces.refused.said-once", went_on and len(lines) == 1, (went_on, len(lines), lines[:2]))


def judge(a, name, color, sides):
    """Each place's surface covers its box, `sides` points a side, with `color`, and no more."""
    at = seen_at(a)
    for place in PLACES:
        side, box = sides[place], node(a, f"sf-{place}")["bounds"]
        seen = [at(box, 2, 2), at(box, side - 3, side - 3), at(box, side + 3, side + 3)]
        check(f"surfaces.{name}.{place}", box[2:] == [side, side] and all(near(c, want) for c, want in zip(seen, (color, color, GRAY))),
              {"box": box, "near corner, far corner, past it": seen})


def main():
    if not os.path.exists(BUNDLE):
        check("surfaces.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="850x200", n=0, painter="gpu", cwd=KIT)
    try:
        a.wait_first_frame(60)
        a.wait_sockets()

        def boxes():
            return [node(a, f"sf-{p}")["bounds"] for p in ("source", "element")]

        judge(a, "first", RED, {"source": 100, "element": 100, "larger": 60})
        check("surfaces.first.told-once", [told(a, f"{p}-first") for p in PLACES] == [[100], [100], [60]], [told(a, f"{p}-first") for p in PLACES])

        judge_list(a)
        judge_focus(a)
        judge_refused(a)

        before = boxes()
        a.inspect.act("sf-swap")
        judge(a, "swapped", BLUE, {"source": 100, "element": 100, "larger": 120})
        # A box that moved would have been told by the renderer, fault or not.
        check("surfaces.swapped.nothing-moved", boxes() == before, before)
        seen = [told(a, f"{p}-second") for p in PLACES]
        check("surfaces.swapped.told-once", seen == [[100], [100], [120]], seen)

        a.inspect.act("sf-grow")
        judge(a, "grown", BLUE, {"source": 130, "element": 100, "larger": 120})
        a.inspect.act("sf-swap")
        judge(a, "back", RED, {"source": 130, "element": 100, "larger": 60})
        seen = [told(a, f"{p}-first") for p in PLACES]
        check("surfaces.back.told-what-changed", seen == [[100, 130], [100], [60]], seen)
    finally:
        a.stop()
        if failures:
            print("--- %s\n%s" % (a.err_path, open(a.err_path, errors="replace").read()[-3000:]), flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
