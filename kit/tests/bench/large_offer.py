#!/usr/bin/env python3
"""What `offer` costs in a folder of 10,000 files (T2888), under our compositor with its test
input: the first draw, a selection moved by an arrow key, Select All, and the start and the drop of a
drag of all of them. A table and an icon grid, with and without `offer`, in turn, ROUNDS times.

A time is from the input to the first commit of the app's window after the app has drawn the new
selection (the client's own WAYLAND_DEBUG lines). After building
packages/components/test/app/largeOffer.tsx to test/app/dist/largeOffer.mjs:

    python3 tests/bench/large_offer.py
"""
import os, re, statistics, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
TEST = os.path.join(KIT, "packages", "components", "test")
sys.path.insert(0, TEST)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import drag_out  # noqa: E402
from compositor import wait_for  # noqa: E402
from kitapp import find  # noqa: E402

ROUNDS = int(os.environ.get("ROUNDS", "5"))
CTRL, A, DOWN = 29, 30, 108
# The second is long enough that 10,000 paths are over what one drag carries.
SHORT = "/srv/pictures"
LONG = "/home/someone/Pictures/Holiday in the mountains, the second week of August, every one of them"
NAMES = {"0": "none", "1": "inline", "kept": "kept"}
COMMIT = re.compile(r"wl_surface[@#]\d+\.commit\(\)")


def until(app, mark, marker, then, act, limit=20):
    """Milliseconds from `act` to the line `then` that follows the line `marker` in the app's log;
    None when it does not come."""
    start = time.monotonic()
    act()
    while time.monotonic() - start < limit:
        text = drag_out.said(app, mark)
        at = text.find(marker)
        if at >= 0 and (then is None or then.search(text, at)):
            return (time.monotonic() - start) * 1000
        time.sleep(0.002)
    return None


def one(desk, view, offers, directory):
    os.environ.update(VIEW=view, OFFER=offers, DIR=directory)
    app, window = desk.app("largeOffer", "600x600")
    got = {"first draw": app.wait_first_frame(30).get("sinceLaunchMs")}
    time.sleep(1)

    def mark():
        return os.path.getsize(app.err_path)

    def key(code):
        desk.ok(cmd="test_key", code=code)

    took = []
    second = None
    for step in range(5):
        # One down in a table, then up again; in a grid the same is a line down.
        code = DOWN if step % 2 == 0 else 103
        took.append(until(app, mark(), "bench: selected 1", COMMIT, lambda: key(code)))
        time.sleep(0.4)
    got["arrow"] = statistics.median(took)

    def select_all():
        desk.ok(cmd="test_key", code=CTRL, state="press")
        key(A)
        desk.ok(cmd="test_key", code=CTRL, state="release")

    got["select all"] = until(app, mark(), "bench: selected 10000", COMMIT, select_all)
    time.sleep(1)
    if offers != "0":
        os.environ.update(VIEW="target")
        target, taking = desk.app("largeOffer", "300x300")
        desk.move((window["x"] + 5, window["y"] + 5))
        # The window that takes opened above: the pointer brings the folder's forward by a press on
        # its title's room, which changes no selection.
        name = next(k for k in (f"{view}-IMG_{n:05}.jpg" for n in range(1, 40)) if find(app.tree(), k))
        x, y, wide, high = find(app.tree(), name)["bounds"]
        row = (int(window["x"] + x + wide / 2), int(window["y"] + y + high / 2))
        desk.move(row)
        desk.button(row, "press")
        since = mark()
        got["drag start"] = until(app, since, "start_drag(", None, lambda: desk.move((row[0] + 24, row[1])), limit=8)
        time.sleep(0.5)
        at = (taking["x"] + 40, taking["y"] + taking["height"] - 40)
        desk.move(at)
        desk.move((at[0] + 1, at[1]))
        time.sleep(1)
        heard = os.path.getsize(target.err_path)
        got["drop"] = until(target, heard, "bench: dropped 10000", None, lambda: desk.button(at, "release"), limit=8)
        dropped = re.findall(r"bench: dropped \d+", drag_out.said(target, heard))
        got["dropped"] = dropped[-1].split()[-1] if dropped else "0"
        got["said"] = [line for line in drag_out.said(app, since).splitlines() if line.startswith("kit: ") and "drag" in line]
    desk.close()
    return got


def main():
    work = tempfile.mkdtemp(prefix="large-offer-")
    os.chmod(work, 0o700)
    desk = drag_out.Desk(work)
    rows = {}
    try:
        for round_ in range(ROUNDS):
            for view in ("table", "grid"):
                for offers in (("1", "kept", "0") if round_ % 2 == 0 else ("0", "kept", "1")):
                    got = one(desk, view, offers, SHORT)
                    print(round_, view, NAMES[offers], got, flush=True)
                    rows.setdefault((view, offers), []).append(got)
        for view in ("table", "grid"):
            print(view, "long paths", one(desk, view, "kept", LONG), flush=True)
        for (view, offers), all_ in sorted(rows.items()):
            for what in ("first draw", "arrow", "select all", "drag start", "drop"):
                took = [g[what] for g in all_ if g.get(what) is not None]
                if took:
                    print("MEDIAN %-5s %-6s %-10s %7.1f ms (%.1f to %.1f, %d)"
                          % (view, NAMES[offers], what, statistics.median(took), min(took), max(took), len(took)), flush=True)
    finally:
        desk.stop()


if __name__ == "__main__":
    main()
