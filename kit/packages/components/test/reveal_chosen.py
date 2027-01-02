#!/usr/bin/env python3
"""A row chosen with the pointer comes wholly clear of the scroll fade (T372; owner, 2026-12-31:
"clicking an overflowing item should bring it into view (and scrollfade aware, so it's fully in
view)"): the sidebar and the sidebar's List of test/app/revealChosen.tsx. For each:

- `reveal-chosen.AREA.below`, `.above`: a row cut at that edge ends clear of the fade there;
- `reveal-chosen.AREA.faded`: so does a row that is whole but under the fade;
- `reveal-chosen.AREA.again`: and the row already chosen, wheeled under the fade and pressed again;
- `reveal-chosen.AREA.clear`: a press on a row in clear view moves nothing;
- `reveal-chosen.AREA.last`, `.first`: the last and the first row take the list to its very end.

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
# The room a row brought into view keeps from an edge: the whole fade (--scroll-fade-length).
CLEAR = 40
COUNT = 24


class Area:
    def __init__(self, a, name):
        self.a, self.name = a, name
        # The pointer stands over the middle of the area for the wheel.
        v = self.view()
        self.x = v[0] + v[2] / 2

    def view(self):
        return bounds(self.a, self.name)

    def row(self, i):
        self.a.inspect.idle(5)
        return bounds(self.a, f"{self.name}-f{i}")

    def gaps(self, i):
        """What is left between the row and the area's top and bottom."""
        v, r = self.view(), self.row(i)
        return r[1] - v[1], v[1] + v[3] - r[1] - r[3]

    def move(self, y):
        window = window_rect(self.a.p.pid)
        pointer("move", int(window["x"] + self.x), int(window["y"] + y))

    def press(self, i):
        v, r = self.view(), self.row(i)
        top, end = max(r[1], v[1]), min(r[1] + r[3], v[1] + v[3])
        self.move((top + end) / 2)
        pointer("click")
        time.sleep(0.8)
        self.a.inspect.idle(5)

    def wheel(self, by):
        v = self.view()
        self.move(v[1] + v[3] / 2)
        pointer("scroll", by)
        time.sleep(1.2)
        self.a.inspect.idle(5)

    def place(self, i, edge, gap):
        """Wheels until the row is `gap` from that edge (negative: cut by it)."""
        for _ in range(6):
            above, below = self.gaps(i)
            off = (gap - below) if edge == "below" else (above - gap)
            if abs(off) <= 3:
                return
            self.wheel(round(off))


def one(a, name):
    s = Area(a, name)
    # (the row, the edge it is near, its gap there, the label)
    for i, edge, gap, label in ((9, "below", -12, "below"), (12, "below", 6, "faded")):
        s.place(i, edge, gap)
        before = s.gaps(i)
        s.press(i)
        after = s.gaps(i)
        check(f"reveal-chosen.{name}.{label}", after[1] >= CLEAR - NEAR and after[0] >= CLEAR - NEAR, {"before": before, "after": after})

    s.place(10, "above", -12)
    before = s.gaps(10)
    s.press(10)
    after = s.gaps(10)
    check(f"reveal-chosen.{name}.above", after[0] >= CLEAR - NEAR, {"before": before, "after": after})

    s.place(10, "above", 6)
    before = s.gaps(10)
    s.press(10)
    after = s.gaps(10)
    check(f"reveal-chosen.{name}.again", after[0] >= CLEAR - NEAR, {"before": before, "after": after})

    s.place(12, "above", 90)
    before = s.gaps(12)
    s.press(12)
    check(f"reveal-chosen.{name}.clear", abs(s.gaps(12)[0] - before[0]) <= NEAR, {"before": before, "after": s.gaps(12)})

    # The last row, just short of the end; then the first, just past the start.
    s.wheel(3000)
    end = s.gaps(COUNT - 1)[1]
    s.wheel(-14)
    before = s.gaps(COUNT - 1)
    s.press(COUNT - 1)
    after = s.gaps(COUNT - 1)
    check(f"reveal-chosen.{name}.last", abs(after[1] - end) <= NEAR, {"before": before, "after": after, "at the end": end})

    s.wheel(-3000)
    start = s.gaps(0)[0]
    s.wheel(14)
    before = s.gaps(0)
    s.press(0)
    after = s.gaps(0)
    check(f"reveal-chosen.{name}.first", abs(after[0] - start) <= NEAR, {"before": before, "after": after, "at the start": start})


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "revealChosen.mjs"), size="500x290",
            painter="shipped" if sys.platform == "darwin" else "cpu")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        for name in ("bar", "lst"):
            one(a, name)
    finally:
        a.stop()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
