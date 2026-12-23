#!/usr/bin/env python3
"""A list that follows its end, in a window whose width and height change in one step (T307). The app
(app/listEnds.tsx) has 200 rows of one line in a wide window and two in a narrow one. The session's
compositor sets the window's size; every frame drawn from then on is read (the frame recorder).

- `list-ends.at-end.*`: the list at its end stays there, its last row's foot on the list's in every
  frame: both ways smaller, both larger, one of each, one way alone, and many steps one after
  another. FAIL without the renderer's rule that reads where the list was before the layout moved
  it with its rows: it is left some rows short of its end where both get smaller.
- `list-ends.wraps.*`: a row is taller in the narrow window than in the wide one, and the layout moves
  the list with its rows; without that the others would pass whatever the rule.
- `list-ends.away.*`: the list short of its end stays short of it, with the same first row, when both
  get smaller. `near`: short by exactly what the layout then moves it by, and by a row less and a row
  more. FAIL without the same rule: the moved list looks as if it had been at its end, and is taken
  there.

At scale 1 and 2, on the CPU painter and as shipped. Linux, in the headless session. Exit status: the
number of failures."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from scroll_into_view import places  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "listEnds.mjs")
WIDE, NARROW = 700, 400
KIT_SECTION = {"id": "com.rougeos.test.ListEnds", "size": [WIDE, 500], "minSize": [300, 200]}
NEAR = 1.0
STEPS = {
    "both-smaller": [(NARROW, 340)],
    "both-larger": [(WIDE, 500)],
    "narrower-taller": [(WIDE, 340), (NARROW, 500)],
    "wider-shorter": [(WIDE, 340)],
    "width": [(NARROW, 340), (WIDE, 340)],
    "height": [(WIDE, 500), (WIDE, 300)],
    "many": [(WIDE, 500)] + [(WIDE - 30 * i, 500 - 16 * i) for i in range(1, 11)],
}


def sway(*args):
    return subprocess.run(["swaymsg", *args], capture_output=True, text=True, timeout=10).stdout


class Window:
    def __init__(self, folder, painter):
        self.a = App(bundle=BUNDLE, size=None, painter=painter, cwd=folder, env={"KIT_WATCH_DRAWN": "ends,e-*"})
        self.a.wait_first_frame()
        self.a.wait_sockets()
        self.a.inspect.idle(5)
        sway(f"[pid={self.a.p.pid}]", "floating", "enable")

    def list(self):
        return next(l for l in self.a.inspect.call("lists")["lists"] if l["id"] == "ends")

    def resize(self, sizes):
        """The frames drawn as the window takes each size in turn, once it rests at the last one."""
        self.a.inspect.call("lists", record=True)
        for w, h in sizes:
            sway(f"[pid={self.a.p.pid}]", "resize", "set", "width", str(w), "px", "height", str(h), "px")
        end = time.time() + 5
        while time.time() < end and abs(self.list()["viewport"] - (sizes[-1][1] - 40)) > NEAR:
            time.sleep(0.02)
        self.a.inspect.idle(5)
        return [f["nodes"] for f in self.a.inspect.call("lists", record=False)["drawn"]]

    def scroll(self, y):
        self.a.inspect.call("scroll", id="ends", y=y)
        end = time.time() + 5
        while time.time() < end and abs(self.list()["offset"] - min(y, self.list()["max"])) > 0.5:
            time.sleep(0.02)
        self.a.inspect.idle(5)

    def stand_short(self, points):
        """The list this far short of its end. Rows built on the way are measured, which moves the end,
        so it is asked for again until it is so."""
        for _ in range(10):
            self.scroll(self.list()["max"] - points)
            if abs(self.short() - points) <= NEAR:
                break
        return self.short()

    def short(self):
        now = self.list()
        return round(now["max"] - now["offset"], 2)


def foot(frame):
    """How far the last row's foot is under the list's; None when the frame does not draw it."""
    if "e-k199" not in frame or "ends" not in frame:
        return None
    row, area = frame["e-k199"]["rect"], frame["ends"]["rect"]
    return round(row[1] + row[3] - area[1] - area[3], 2)


def height(frame):
    """The height of a row in the list."""
    row = first_row(frame)
    return frame[row[1]]["rect"][3] if row else 0


def first_row(frame):
    """The first row whose top is in the list, or just above it, and that top's distance from the list's."""
    area = frame["ends"]["rect"]
    rows = sorted((round(n["rect"][1] - area[1], 2), id) for id, n in frame.items() if id.startswith("e-") and n["rect"][1] - area[1] > -NEAR)
    return rows[0] if rows else None


def run(folder, painter, scale):
    where = f"{painter}.{scale}x"
    w = Window(folder, painter)
    try:
        for name, sizes in STEPS.items():
            if len(sizes) > 1:
                w.resize(sizes[:1])
            w.scroll(10 ** 6)
            frames = w.resize(sizes[-1:] if name != "many" else sizes[1:])
            feet = [foot(f) for f in frames]
            rest = w.list()
            ok = bool(feet) and all(d is not None and abs(d) <= NEAR for d in feet) and rest["max"] - rest["offset"] <= NEAR
            check(f"list-ends.at-end.{name}.{where}", ok, {"to": sizes[-1], "foot": feet[:6], "frames": len(feet), "short_by": w.short()})

        # What the layout moves the list by, away from the end, when only the width changes.
        w.resize([(WIDE, 500)])
        w.scroll(w.list()["max"] - 900)
        before, tall = w.list()["offset"], height(places(w.a))
        w.resize([(NARROW, 500)])
        moved = round(w.list()["offset"] - before, 2)
        heights = [tall, height(places(w.a))]
        check(f"list-ends.wraps.{where}", heights[1] > heights[0] + NEAR and moved > NEAR, {"row_heights": heights, "layout_moves": moved})
        for name, distances in (("far", [900]), ("near", [moved - 20, moved, moved + 20])):
            seen = []
            for short in distances:
                w.resize([(WIDE, 500)])
                was, at = w.stand_short(short), first_row(places(w.a))
                frames = w.resize([(NARROW, 340)])
                tops = [round(f[at[1]]["rect"][1] - f["ends"]["rect"][1], 2) if at[1] in f else None for f in frames]
                stood = abs(was - short) <= NEAR and was > NEAR
                stayed = bool(tops) and all(t is not None and abs(t - at[0]) <= NEAR for t in tops) and w.short() > NEAR
                seen.append({"ok": stood and stayed, "asked": short, "short_by": [was, w.short()], "row": at, "its_top": tops[:3]})
            check(f"list-ends.away.{name}.{where}", all(s["ok"] for s in seen), {"layout_moves": moved, "tried": seen})
    except Exception as e:
        check(f"list-ends.{where}", False, {"error": repr(e)[:600], "status": w.a.p.poll()})
    finally:
        w.a.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("list-ends.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    display = json.loads(sway("-t", "get_outputs", "-r"))[0]
    with tempfile.TemporaryDirectory(prefix="kit-list-ends-", dir="/tmp") as folder:
        with open(os.path.join(folder, "package.json"), "w") as f:
            json.dump({"name": "list-ends", "private": True, "kit": KIT_SECTION}, f)
        try:
            for scale in (1, 2):
                sway("output", display["name"], "scale", str(scale))
                for painter in ("cpu", "shipped"):
                    run(folder, painter, scale)
        finally:
            sway("output", display["name"], "scale", str(display["scale"]))
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
