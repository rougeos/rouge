#!/usr/bin/env python3
"""The table's column header and resizable columns (T191; src/table.tsx), in table `r` of
test/app/tables.tsx (four columns over 10,000 rows), with real pointer input, read from the
window's pixels and the inspect tree:
  - a pressed header hides the separators on both of its sides, light and dark;
  - a drag on a resizable column's separator changes its width by the drag's distance and
    reports it; the minimum and maximum hold; the header and the rows move in the same frames;
    remounting with the same widths draws the same columns; the frame times of the drag;
  - the columns stay at the pointer while the app answers each width late (T135).
Its own part (`table-columns`, the second shard), so that the `tables` part, which shares a time
limit with main, menus and desktop, does not grow. Linux, in the headless session
(tests/lib/session.sh).
  python3 table_columns.py"""
import math, os, sys, tempfile, time
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, pointer, send_input, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key  # noqa: E402
from behaviour import bounds, focused, node, out, text_in  # noqa: E402


def header_press_checks(a):
    """T191 (src/table.tsx): while a column header is pressed, the separators on both of its sides
    are not drawn (the header's ground shows in their column), the others are; they return on
    release, and nothing moves. A header that does not sort takes no press and hides nothing.
    Read from the window's own pixels, light and dark, in table `r` (four columns: Name, Date
    Modified, Size that does not sort, Kind). A separator's column is the point just before the
    next header cell; it is drawn where its middle differs from the same column 3 pt from the
    header's top (the line is 16 pt tall and centred; the ground is the same at both rows)."""
    d = tempfile.mkdtemp(prefix="kit-header-press-")
    o = window_rect(a.p.pid)
    diff = lambda c, e: max(abs(c[i] - e[i]) for i in range(3))
    cells = ["r-h-name", "r-h-modified", "r-h-size", "r-h-kind"]

    def park():
        pointer("move", o["x"] + 5, o["y"] + o["height"] - 5)
        time.sleep(0.2)

    def seen(name):
        """Per separator (before Date Modified, Size and Kind): how far it is drawn, and its
        column's colour at the middle against the ground beside the header (the table's top
        edge, outside any cell)."""
        a.inspect.idle(5)
        time.sleep(0.15)
        hd = bounds(a, "r-header")
        r = [int(hd[0]), int(hd[1]), int(hd[2]) + 1, int(hd[3]) + 1]
        path = os.path.join(d, f"{name}.png")
        a.inspect.call("snapshot", path=path, rect=r)
        im = Image.open(path).convert("RGB")
        sx = im.width / r[2]
        px = lambda X, Y: im.getpixel((min(im.width - 1, int((X - r[0]) * sx)), min(im.height - 1, int((Y - r[1]) * sx))))
        mid, top = hd[1] + 14, hd[1] + 3
        res = []
        for c in cells[1:]:
            x = bounds(a, c)[0] - 0.5
            res.append({"drawn": diff(px(x, mid), px(x, top)), "boxes": [bounds(a, c) for c in cells]})
        return res

    def held(id, act):
        """Runs `act` with the pointer held on header `id`, then moves off and releases (no sort)."""
        x, y = centre(a, id)
        pointer("move", int(x), int(y))
        pointer("down")
        try:
            return act()
        finally:
            pointer("move", int(x), int(y) + 300)
            time.sleep(0.1)
            pointer("up")
            time.sleep(0.2)
            park()

    drawn = lambda v: [x["drawn"] >= 6 for x in v]
    sort_before = out(a, "docsort")
    for dark in (False, True):
        mode = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        park()
        time.sleep(0.3)
        rest = seen(f"{mode}-rest")
        check(f"table.header-press.{mode}.rest-3", drawn(rest) == [True, True, True], rest)
        boxes = rest[0]["boxes"]
        v = held("r-h-modified", lambda: seen(f"{mode}-modified-pressed"))
        check(f"table.header-press.{mode}.middle-hides-both", drawn(v) == [False, False, True] and all(x["drawn"] <= 2 for x in v[:2])
              and v[0]["boxes"] == boxes, {"seen": v, "at rest": boxes})
        if dark:
            # The ends and the header that does not sort are the same in dark: checked in light.
            after = seen(f"{mode}-after")
            check(f"table.header-press.{mode}.back-on-release", drawn(after) == [True, True, True] and out(a, "docsort") == sort_before,
                  {"after": after, "sort": out(a, "docsort")})
            break
        v = held("r-h-name", lambda: seen(f"{mode}-name-pressed"))
        check(f"table.header-press.{mode}.first-hides-its-one", drawn(v) == [False, True, True], v)
        v = held("r-h-kind", lambda: seen(f"{mode}-kind-pressed"))
        check(f"table.header-press.{mode}.last-hides-its-one", drawn(v) == [True, True, False], v)
        # Size does not sort: no press, nothing hidden (as before T191).
        v = held("r-h-size", lambda: seen(f"{mode}-size-pressed"))
        check(f"table.header-press.{mode}.not-sortable-hides-none", drawn(v) == [True, True, True], v)
        after = seen(f"{mode}-after")
        check(f"table.header-press.{mode}.back-on-release", drawn(after) == [True, True, True] and out(a, "docsort") == sort_before,
              {"after": after, "sort": out(a, "docsort")})
    a.inspect.call("appearance", dark=None)
    park()


def resize_checks(a):
    """T191 (src/table.tsx): resizable columns in table `r` (10,000 rows; Name, Date Modified and
    Size resizable, the app holding their widths in `out-widths`; Kind flexible). A drag on a
    column's separator changes its width by the drag's distance and reports it; the columns
    before it keep their widths and the ones after it move; the minimum (its title and sort mark)
    and the maximum (its own, or what leaves Kind its minimum) hold; the header and the rows move
    in the same frames; remounting with the same widths draws the same columns; no sort. The frame
    times of a drag over the 10,000 rows are printed."""
    o = window_rect(a.p.pid)
    widths = lambda: [int(x) for x in (out(a, "widths") or "0,0,0").split(",")]
    boxes = lambda: {c: bounds(a, f"r-h-{c}") for c in ("name", "modified", "size", "kind")}
    sort_before = out(a, "docsort")
    sep = node(a, "r-resize-modified")
    check("table.resize.a11y", sep.get("role") == "separator" and sep.get("label") == "Date Modified Width" and not node(a, "r-resize-kind")
          and "r-resize-modified" not in (focused(a) or ""), [sep.get("role"), sep.get("label"), sorted(sep.keys())])

    def drag(id, dx, step=25, record=False):
        """Presses the middle of `id`, moves `dx` points in steps, releases."""
        x, y = centre(a, id)
        pointer("move", int(x), int(y))
        time.sleep(0.15)
        if record:
            a.inspect.call("lists", record=True)
            time.sleep(0.1)
        pointer("down")
        n = max(1, abs(dx) // step)
        for i in range(1, n + 1):
            pointer("move", int(x) + round(dx * i / n), int(y))
            time.sleep(0.016)
        time.sleep(0.2)
        pointer("up")
        a.inspect.idle(5)
        time.sleep(0.3)
        return a.inspect.call("lists", record=False) if record else None

    w0, b0 = widths(), boxes()
    rec = drag("r-resize-modified", 40, step=4, record=True)
    w1, b1 = widths(), boxes()
    check("table.resize.drag-changes-width-by-distance", w1 == [w0[0], w0[1] + 40, w0[2]] and b1["modified"][2] == b0["modified"][2] + 40
          and b1["name"] == b0["name"] and b1["size"][0] == b0["size"][0] + 40 and b1["size"][2] == b0["size"][2]
          and b1["kind"][0] == b0["kind"][0] + 40, {"widths": [w0, w1], "boxes": [b0, b1]})
    # The cells of the resizable columns carry test ids (`r-d0-size`); Kind's do not.
    cell = bounds(a, "r-d0-modified")
    check("table.resize.rows-follow", cell and abs(cell[2] - w1[1]) < 0.5 and abs(bounds(a, "r-d0-size")[0] - b1["size"][0]) < 0.5,
          {"cell": cell, "header size": b1["size"], "row size": bounds(a, "r-d0-size")})
    # Every frame drawn during the drag places the size column's header cell and its first row's
    # cell at the same x: no frame shows the header ahead of the rows, or behind.
    drawn = (rec or {}).get("drawn") or []
    apart = [(f["nodes"]["r-h-size"]["rect"][0], f["nodes"]["r-d0-size"]["rect"][0]) for f in drawn
             if "r-h-size" in f["nodes"] and "r-d0-size" in f["nodes"]]
    moved = sorted({round(h) for h, _ in apart})
    check("table.resize.header-and-rows-in-the-same-frames", len(moved) >= 5 and all(abs(h - r) < 0.5 for h, r in apart),
          {"frames": len(apart), "places": moved[:3] + moved[-3:], "apart": [x for x in apart if abs(x[0] - x[1]) >= 0.5][:5]})
    times = sorted((f.get("update") or 0) + (f.get("encode") or 0) for f in (rec or {}).get("frames") or [])
    if times:
        pct = lambda q: round(times[min(len(times) - 1, int(q * len(times)))], 2)
        print(f"INFO table.resize.frame-times over 10,000 rows: {len(times)} frames, update+encode p50 {pct(0.5)} ms, p95 {pct(0.95)} ms, max {round(times[-1], 2)} ms", flush=True)
    check("table.resize.frames-recorded", len(times) > 0, len(times))
    # The minimum: Date Modified's title and its sort mark, whatever the drag asks.
    title = text_in(node(a, "r-h-modified"), "Date Modified")
    drag("r-resize-modified", -300)
    w2 = widths()
    check("table.resize.minimum-holds", title and w2[1] < w1[1] and w2[1] >= title[2] + 32 - 1 and w2[1] <= title[2] + 32 + 1
          and w2[0] == w1[0] and w2[2] == w1[2], {"widths": w2, "title": title})
    # Size's own maximum (120).
    drag("r-resize-size", 200)
    w3 = widths()
    check("table.resize.own-maximum-holds", w3[2] == 120 and w3[:2] == w2[:2], w3)
    # The table's room: Name as wide as it goes leaves Kind its minimum (its title and sort mark).
    drag("r-resize-name", 600)
    w4, b4, t = widths(), boxes(), bounds(a, "r")
    kind = text_in(node(a, "r-h-kind"), "Kind")
    room = t[2] - 20 - w4[1] - w4[2]
    check("table.resize.stops-at-the-tables-edge", kind and abs(w4[0] - (room - (kind[2] + 32))) <= 1 and b4["kind"][0] + b4["kind"][2] <= t[0] + t[2] + 0.5,
          {"widths": w4, "table": t, "kind": b4["kind"], "kind title": kind})
    check("table.resize.no-sort", out(a, "docsort") == sort_before, [sort_before, out(a, "docsort")])
    # Nothing is kept by the table: built again with the same widths, the same columns.
    before = boxes()
    click(a, "remount")
    a.inspect.idle(5)
    time.sleep(0.3)
    after = boxes()
    check("table.resize.remount-same-widths", widths() == w4 and after == before and abs(bounds(a, "r-d0-modified")[2] - w4[1]) < 0.5,
          {"before": before, "after": after, "widths": widths()})
    # Back to the starting widths, by drags, for what follows.
    drag("r-resize-name", w0[0] - w4[0])
    pointer("move", o["x"] + 5, o["y"] + o["height"] - 5)


def resize_late_app_checks(a):
    """T135 (docs/drags.md): the app answering each width 40 ms late. Every frame shows the columns
    at the pointer's last move handled before it began, the header and the rows together, and no
    frame goes back, the release included; Escape gives the width back."""
    widths = lambda: [int(x) for x in out(a, "widths").split(",")]
    # Without the pause `pointer` makes after each event, in which the app would catch up.
    raw = lambda *c: send_input(" ".join(str(v) for v in c) + "\n")
    a.action("slow-widths")
    a.inspect.idle(5)
    w0, start = widths(), bounds(a, "r-h-size")[0]
    x, y = (int(v) for v in centre(a, "r-resize-modified"))
    raw("move", x, y)
    time.sleep(0.15)
    a.inspect.call("lists", record=True)
    raw("down")
    time.sleep(0.1)
    for i in range(1, 21):
        raw("move", x + 3 * i, y)
        time.sleep(1 / 60)
    raw("up")
    until = time.time() + 5
    while time.time() < until and widths()[1] != w0[1] + 60:
        time.sleep(0.05)
    a.inspect.idle(5)
    time.sleep(0.2)
    drawn = [(f["at"], f["nodes"]["r-h-size"]["rect"][0], f["nodes"]["r-d0-size"]["rect"][0])
             for f in a.inspect.call("lists", record=False).get("drawn") or [] if "r-h-size" in f["nodes"] and "r-d0-size" in f["nodes"]]
    # Moves that reach the window in one frame are merged into the last of them, so the n-th move
    # handled has gone at least n steps.
    inputs = a.inspect.call("drags").get("inputs", [])
    down = max((i for i, m in enumerate(inputs) if m.get("phase") == "down"), default=len(inputs))
    moves = [m for m in inputs[down:] if m.get("phase") == "move"]
    handled = [(m["input"] + m["ui"], 3 * (k + 1)) for k, m in enumerate(moves)]
    behind = []
    for at, h, _ in drawn:
        due = [t for (w, t) in handled if w < at - 5]
        if due and h - start < due[-1] - 0.01:
            behind.append([round(h - start, 1), due[-1]])
    back = [(p, q) for (_, p, _), (_, q, _) in zip(drawn, drawn[1:]) if q < p - 0.01]
    apart = [(h, r) for _, h, r in drawn if abs(h - r) >= 0.5]
    check("table.resize.at-the-pointer-with-a-late-app", 0 < len(moves) <= 20 and len(drawn) > 5 and not behind and not back and not apart
          and widths() == [w0[0], w0[1] + 60, w0[2]] and bounds(a, "r-h-size")[0] == start + 60,
          {"moves": len(moves), "frames": len(drawn), "behind": behind[:5], "back": back[:5], "apart": apart[:5], "widths": [w0, widths()]})
    x += 60
    raw("move", x, y)
    raw("down")
    time.sleep(0.1)
    for i in range(1, 11):
        raw("move", x - 6 * i, y)
        time.sleep(1 / 60)
    time.sleep(0.3)
    moved = widths()
    key("Escape")
    raw("up")
    a.inspect.idle(5)
    time.sleep(0.3)
    check("table.resize.escape-restores", moved[1] == w0[1] and widths()[1] == w0[1] + 60 and bounds(a, "r-h-size")[0] == start + 60,
          {"moved": moved, "after": widths(), "size at": bounds(a, "r-h-size")[0], "want": start + 60})
    a.action("slow-widths")


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "tables.mjs"), size="900x620", env={"KIT_WATCH_DRAWN": "r-h-size,r-d0-size"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        header_press_checks(a)
        resize_checks(a)
        resize_late_app_checks(a)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
