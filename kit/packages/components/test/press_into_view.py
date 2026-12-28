#!/usr/bin/env python3
"""A press on a row that is partly out of view brings it in (T1953): the list, the table and the icon
grid of test/app/pressIntoView.tsx, pressed with the session's pointer. For each:

- `press-into-view.AREA.below`: a row cut at the bottom ends the content's padding from the area's
  end, and is selected;
- `press-into-view.AREA.above`: a row cut at the top starts that far from the area's start;
- `press-into-view.AREA.whole`: a press on a row wholly in view, at the edge, moves nothing;
- `press-into-view.list.last`: the last row, cut, ends the padding from the end.

Linux, in the headless session. Exit status: the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App, pointer, window_rect  # noqa: E402
from reading import bounds  # noqa: E402

# Half a point: an edge the display's pixels may round.
NEAR = 0.6
# Each area's padding above its first row and below its last: what is left between a row brought in and
# the edge. Under a grid's item there is also the 8 points of its own line.
ROOM = {"list": 3, "table": 8, "grid": 8}
UNDER = {"grid": 8}
# An item's prefix in each area, and how many there are.
COUNT = 30


def rows(a, area):
    """The area's items that are built, as (top, height, x of the middle, id), from the top."""
    a.inspect.idle(5)
    out = []
    for i in range(COUNT):
        b = bounds(a, f"{area}-f{i}")
        if b:
            out.append((b[1], b[3], b[0] + b[2] / 2, f"{area}-f{i}"))
    return sorted(out)


def view(a, area):
    b = bounds(a, f"{area}-list")
    return b[1], b[1] + b[3]


def press(a, x, y):
    window = window_rect(a.p.pid)
    pointer("move", int(window["x"] + x), int(window["y"] + y))
    pointer("click")
    time.sleep(0.4)
    a.inspect.idle(5)


def cut(a, area, edge):
    """The first item cut by the area's `edge` with at least 3 points of it in view."""
    top, end = view(a, area)
    for y, h, x, id in rows(a, area):
        seen = min(y + h, end) - max(y, top)
        outside = y + h > end + 1 if edge == "end" else y < top - 1
        if outside and seen >= 3:
            return y, h, x, id, (max(y, top) + min(y + h, end)) / 2
    return None


def one(a, area):
    room = ROOM[area]
    for name, edge in (("below", "end"), ("above", "start")):
        found = cut(a, area, edge)
        if not found:
            check(f"press-into-view.{area}.{name}", False, {"no item is cut at the": edge, "rows": rows(a, area)[:8]})
            continue
        _, _, x, id, at = found
        press(a, x, at)
        top, end = view(a, area)
        now = bounds(a, id)
        space = end - now[1] - now[3] if edge == "end" else now[1] - top
        want = room + (UNDER.get(area, 0) if edge == "end" else 0)
        check(f"press-into-view.{area}.{name}", abs(space - want) <= NEAR, {"space": round(space, 2), "row": now, "view": [top, end]})
    top, end = view(a, area)
    inside = [r for r in rows(a, area) if r[0] >= top - NEAR and r[0] + r[1] <= end + NEAR]
    before = {r[3]: r[0] for r in rows(a, area)}
    moved = None
    if inside:
        # The last one wholly in view: the closest to the end.
        y, h, x, _ = inside[-1]
        press(a, x, y + h / 2)
        # Which rows are built can change; where each one is must not.
        moved = {r[3]: (before[r[3]], r[0]) for r in rows(a, area) if r[3] in before and abs(r[0] - before[r[3]]) > NEAR}
    check(f"press-into-view.{area}.whole", bool(inside) and not moved, {"pressed": inside[-1:], "moved": dict(list((moved or {}).items())[:3])})


def last(a):
    # 30 rows of 24 points and the padding, less the view: the end; 14 short of it cuts the last row.
    top, end = view(a, "list")
    a.inspect.call("scroll", id="list-list", y=COUNT * 24 + 2 * ROOM["list"] - (end - top) - 14)
    found = cut(a, "list", "end")
    if not found or found[3] != "list-f29":
        check("press-into-view.list.last", False, {"the last row is not cut": found})
        return
    _, _, x, id, at = found
    press(a, x, at)
    top, end = view(a, "list")
    now = bounds(a, id)
    check("press-into-view.list.last", abs(end - now[1] - now[3] - ROOM["list"]) <= NEAR, {"row": now, "view": [top, end]})


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "pressIntoView.mjs"), size="760x220", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        for area in ("list", "table", "grid"):
            one(a, area)
        last(a)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
