#!/usr/bin/env python3
"""Bringing the first or the last row of a padded scroll area into view keeps the padding in sight
(T1628): the window of test/app/revealPadding.tsx, whose three areas have 12 points around their
rows. For each area, `native.reveal` of the last row, then of the first:

- `reveal-padding.AREA.last`: the last row ends 12 points from the area's far edge;
- `reveal-padding.AREA.first`: the first row starts 12 points from the area's near edge;
- `reveal-padding.tight`: in an area with room for 4 points at each side of a row, a row in the
  middle is brought into view with those;
- `reveal-padding.offset`: an area taken to an offset it is given is exactly there: its first row
  30 points up from where it starts.

Judged on where things are once the window is at rest, through the inspect interface. Exit status:
the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App  # noqa: E402

PADDING = 12
# Half a point: an edge the display's pixels may round.
NEAR = 0.6


def rects(a):
    """Where the named elements are, once two reads agree."""
    def read():
        out, stack = {}, [a.tree()]
        while stack:
            n = stack.pop()
            for c in n if isinstance(n, list) else [n]:
                if c.get("id") and c.get("bounds"):
                    out[c["id"]] = c["bounds"]
                stack.append(c.get("children") or [])
        return out
    end, last = time.time() + 5, read()
    while True:
        a.inspect.idle(5)
        now = read()
        if now == last or time.time() > end:
            return now
        last = now


def run(a):
    # (the axis's place in a rect, its size's place)
    for area, at, size in (("held", 1, 3), ("own", 1, 3), ("side", 0, 2), ("list", 1, 3), ("virtual", 1, 3)):
        # The virtual list has six rows.
        for edge, row in (("last", 5 if area == "virtual" else 9), ("first", 0)):
            a.action(f"show-{area}-{row}")
            a.inspect.idle(5)
            r = rects(a)
            v, x = r[area], r[f"{area}-{row}"]
            space = v[at] + v[size] - x[at] - x[size] if edge == "last" else x[at] - v[at]
            check(f"reveal-padding.{area}.{edge}", abs(space - PADDING) <= NEAR,
                  {"space": round(space, 2), "row": x, "area": v})

    a.action("show-tight-5")
    a.inspect.idle(5)
    r = rects(a)
    v, x = r["tight"], r["tight-5"]
    above, below = x[1] - v[1], v[1] + v[3] - x[1] - x[3]
    # The area is 32 high and the row 24: 4 are left at each side, and at least at one of them.
    check("reveal-padding.tight", above >= -NEAR and below >= -NEAR and min(above, below) >= 4 - NEAR,
          {"above": round(above, 2), "below": round(below, 2), "row": x, "area": v})

    a.action("offset-held")
    a.inspect.idle(5)
    r = rects(a)
    space = r["held-0"][1] - r["held"][1]
    check("reveal-padding.offset", abs(space - (PADDING - 30)) <= NEAR, {"first row from the area's top": round(space, 2)})


def main():
    # On macOS the renderer chooses what draws, as in the other checks there.
    a = App(bundle=os.path.join(HERE, "app", "dist", "revealPadding.mjs"), size="640x840",
            painter="shipped" if sys.platform == "darwin" else "cpu")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        run(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
