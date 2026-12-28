#!/usr/bin/env python3
"""The one row of a sidebar's list whose items have a line under their title (T1593). The app is
app/sidebarRows.tsx. Places are in points, from the row's own box, which is its highlight. Inks are
read from pictures of the texts.

- `sidebar-rows.plain.height`: 52, also for the item with no subtitle, and though the list is given a
  small size and a row height.
- `.plain.title`: 13 pt in medium, 12 in from the highlight; `.plain.end`: the time and the count end
  12 before its end; `.plain.lines`: the time on the title's line, though asked at the row's middle;
  `.plain.no-subtitle`: the title of an item without one stands where the others' do; `.plain.count`:
  and so does the title over a count.
- `.pictured`, `.icons`: 52, the title after the disc or the icon, 6 before the end.
- `.details.height`: 67 for every row; `.details.lines`: the three lines 15 and 16 apart;
  `.details.ink.*`: the subject in the title's ink, in light and dark, on the selection too.
- `.content`: a list outside a sidebar keeps 40, regular weight and 6.
- `.grows`: a second line given to a list that is on screen makes its rows 67 and is drawn.

It goes through the inspect interface alone. Exit status: the number of failures."""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from caret import read_png  # noqa: E402

WIDTH = 820
SHOTS = os.path.join(KIT, "tests", "results", "sidebar-rows")
BUNDLE = os.path.join(HERE, "app", "dist", "sidebarRows.mjs")
# A text that is not where it is looked for: no check holds with it, and the script goes on.
MISSING = {"rect": [0, 0, 1, 1], "left": -999, "end": -999, "top": -999, "width": 0, "height": 0, "font": {"size": 0, "weight": 0}}


def near(x, y):
    return abs(x - y) <= 0.6


class Row:
    """One row as drawn: its box (the highlight), its texts from the box's corner, and the count's
    capsule. A list's rows are drawn from a template, so its texts have no name in the tree: they
    are the elements with a font inside the row's box, told apart by their size and their line."""

    def __init__(self, a, id):
        els = a.inspect.call("layout")["elements"]
        x, y, self.width, self.height = next(e["rect"] for e in els if e["id"] == id)

        def inside(e):
            left, top, width, height = e["rect"]
            return left >= x - 0.5 and top >= y - 0.5 and left + width <= x + self.width + 0.5 and top + height <= y + self.height + 0.5

        def placed(e):
            left, top, width, height = e["rect"]
            return {"rect": e["rect"], "left": left - x, "end": x + self.width - left - width, "top": top - y, "width": width, "height": height, "font": e.get("font") or {}}

        texts = [placed(e) for e in els if "font" in e and inside(e)]
        self.title = next((t for t in texts if t["font"]["size"] == 13), MISSING)
        # The other lines by how far below the title's they start: the accessory is on its line.
        small = [t for t in texts if t["font"]["size"] == 12]
        at = self.title["top"]
        self.accessory, self.subtitle, self.detail = (next((t for t in small if abs(t["top"] - at - down) <= 3), MISSING) for down in (0, 16, 31))
        count = next((t for t in texts if t["font"]["size"] == 11), None)
        self.capsule = MISSING
        if count:
            boxes = [placed(e) for e in els if "font" not in e and inside(e)]
            self.capsule = next((b for b in boxes if b["height"] == 16 and b["width"] < 40 and b["left"] <= count["left"] <= b["left"] + b["width"]), MISSING)

    def __repr__(self):
        def said(t):
            return None if t is MISSING else f"{t['left']:.1f},{t['top']:.1f} end {t['end']:.1f} {t['font'].get('size')}/{t['font'].get('weight')}"
        return f"{self.width}x{self.height} title {said(self.title)}, accessory {said(self.accessory)}, subtitle {said(self.subtitle)}, detail {said(self.detail)}, count {said(self.capsule)}"


def ink(picture, text):
    """The color of a text as drawn: the pixel of its box, in a picture of the window, farthest
    from the box's corner."""
    wide, _, rows = picture[:3]
    scale = wide / WIDTH
    left, top, width, height = (round(v * scale) for v in text["rect"])
    box = [row[left:left + width] for row in rows[top:top + height]]
    ground = box[0][0]
    return max((p for row in box for p in row), key=lambda p: sum(abs(p[i] - ground[i]) for i in range(3)))[:3]


def alike(p, q):
    return max(abs(p[i] - q[i]) for i in range(3)) <= 24


def run(a):
    plain = {k: Row(a, f"plain-{k}") for k in "abc"}
    p, q, c = plain["a"], plain["b"], plain["c"]
    check("sidebar-rows.plain.height", all(near(r.height, 52) for r in plain.values()), plain)
    check("sidebar-rows.plain.title", near(p.title["left"], 12) and p.title["font"]["weight"] == 500, p)
    check("sidebar-rows.plain.end", near(p.accessory["end"], 12) and near(c.capsule["end"], 12), (p, c))
    check("sidebar-rows.plain.lines", near(p.subtitle["top"] - p.title["top"], 16), p)
    check("sidebar-rows.plain.no-subtitle", near(q.title["top"], p.title["top"]), (p, q))
    # The count's line is kept at the others' height, though its capsule is a point taller.
    check("sidebar-rows.plain.count", abs(c.title["top"] - p.title["top"]) <= 0.2, (p, c))
    for name, left in (("pictured", 46), ("icons", 28)):
        r = Row(a, f"{name}-a")
        check(f"sidebar-rows.{name}", near(r.height, 52) and near(r.title["left"], left) and near(r.accessory["end"], 6) and r.title["font"]["weight"] == 500, r)
    d, e = Row(a, "details-a"), Row(a, "details-b")
    check("sidebar-rows.details.height", near(d.height, 67) and near(e.height, 67) and near(e.title["top"], d.title["top"]), (d, e))
    check("sidebar-rows.details.lines", near(d.subtitle["top"] - d.title["top"], 16) and near(d.detail["top"] - d.subtitle["top"], 15), d)
    for dark in (False, True):
        look = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        a.inspect.idle(5)
        path = os.path.join(SHOTS, f"{look}.png")
        a.inspect.call("snapshot", path=path)
        picture = read_png(path)
        seen = {f"{row}.{part}": ink(picture, getattr(r, part))
                for row, r in (("selected", d), ("rest", e)) for part in ("title", "accessory", "subtitle") if getattr(r, part) is not MISSING}
        check(f"sidebar-rows.details.ink.{look}",
              len(seen) == 6 and alike(seen["selected.subtitle"], seen["selected.accessory"]) and alike(seen["rest.subtitle"], seen["rest.title"])
              and not alike(seen["rest.subtitle"], seen["rest.accessory"]), seen)
    r = Row(a, "content-a")
    check("sidebar-rows.content", near(r.height, 40) and near(r.title["left"], 6) and r.title["font"]["weight"] == 400, r)
    before = Row(a, "grows-a")
    a.action("grow")
    a.inspect.idle(5)
    after = Row(a, "grows-a")
    check("sidebar-rows.grows", near(before.height, 52) and near(after.height, 67) and after.detail is not MISSING, (before, after))


def main():
    os.makedirs(SHOTS, exist_ok=True)
    if not os.path.exists(BUNDLE):
        check("sidebar-rows.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size=f"{WIDTH}x560", painter="cpu")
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
