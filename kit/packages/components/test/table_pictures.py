#!/usr/bin/env python3
"""Pictures in a table's rows (T642; src/table.tsx, `picture`), in the table of
test/app/tablePictures.tsx: 200 rows of 24 pt, the first with a picture of one flat color each.

- the picture is fitted whole in the icon's 16 pt box at its own shape, centered where the icon is:
  32 by 16, 16 by 32, 32 by 32, 2 by 2, 64 by 2 (never under a point) and 300 by 200, from the box
  drawn and from the colors on screen, the thin line over its outer pixels included;
- the line and the small corner are the picture's own, not the box's: the row's ground shows at the
  corner, the line over the picture halfway along its side, and the picture alone inside it;
- a row with a picture is as tall as one without, and its text starts at the same place;
- a row with none keeps its icon: one whose pixels were refused, one whose picture was removed, one
  whose picture was released (which draws nothing and fails nothing);
- sizes and lengths that do not agree, or are over the limits, are refused, each with its kind;
- a picture that arrives sends its own row's record and no other; another in its place is drawn, and
  the first one's pixels are gone; writing over the array a picture was made of changes nothing;
- a click selects and the arrows move the selection over rows with pictures, which keep their colors.

Linux, in the shard's session:

    python3 packages/components/test/table_pictures.py
"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import node, out, walk  # noqa: E402
from images import near, read_ppm, screenshot_ppm  # noqa: E402
from kitapp import App, RUN  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "tablePictures.mjs")
RED, GREEN, BLUE, CYAN, ORANGE = (224, 48, 48), (32, 160, 64), (48, 80, 224), (0, 176, 200), (240, 128, 0)
# Each row's picture: its box in points and its color.
FITS = {
    "r0": ((16, 8), RED), "r1": ((8, 16), BLUE), "r2": ((16, 16), GREEN),
    "r3": ((16, 16), ORANGE), "r4": ((16, 1), RED), "r6": ((16, 16 * 200 / 300), CYAN),
}


def lined(color):
    """A picture's color under its line: `line-2` in light, black at 20%."""
    return tuple(round(c * 0.8) for c in color)


def drawn(a, *ids):
    return a.inspect.call("drawn", ids=list(ids)) or {}


def picture(a, row):
    """The box a row's picture is drawn in, or None when it has none."""
    return (drawn(a, f"p-{row}-picture").get(f"p-{row}-picture") or {}).get("bounds")


def text_start(a, row):
    n = node(a, f"p-{row}")
    return [c["bounds"][0] - n["bounds"][0] for c in walk(n) if c is not n and c.get("role") == "text"][:1]


class Screen:
    """What the window shows, once everything asked before is on it."""

    def __init__(self, a):
        path = os.path.join(RUN, "table-pictures.ppm")
        screenshot_ppm(a, path)
        self.w, self.h, self.px = read_ppm(path)

    def at(self, x, y):
        i = (int(y) * self.w + int(x)) * 3
        return tuple(self.px[i:i + 3])

    def spread(self, box, *colors):
        """The columns and rows of `box` in which one of `colors` shows, as [x, y, width, height]."""
        x0, y0, w, h = (int(v) for v in box)
        hits = [(x, y) for y in range(y0, y0 + h) for x in range(x0, x0 + w) if any(near(self.at(x, y), c) for c in colors)]
        if not hits:
            return None
        xs, ys = [x for x, _ in hits], [y for _, y in hits]
        return [min(xs), min(ys), max(xs) - min(xs) + 1, max(ys) - min(ys) + 1]


def place(a, row):
    """The icon's place in a row: 22 pt wide, as tall as the row, 8 pt inside it."""
    x, y, _, h = node(a, f"p-{row}")["bounds"]
    return [x + 8, y, 22, h]


def inked(a, screen, row):
    """Whether the icon's place holds the icon: ink of no color, and none of a picture's."""
    x, y, w, h = place(a, row)
    base = screen.at(x + 1, y + 2)
    ink = [c for c in (screen.at(i, j) for j in range(int(y), int(y + h)) for i in range(int(x), int(x + w))) if not near(c, base, 12)]
    return len(ink) > 8 and all(max(c) - min(c) < 40 for c in ink)


def sent(a):
    a.inspect.idle(5)
    a.inspect.act("do-count")
    a.inspect.idle(5)
    return int(out(a, "sent"))


def held(a):
    return a.inspect.call("memory")["pixels"]


def main():
    if not os.path.exists(BUNDLE):
        check("table-pictures.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (its part builds it)")
        return len(failures)
    a = App(bundle=BUNDLE, size="700x620", n=0, painter="cpu", cwd=KIT)
    try:
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(5)
        screen = Screen(a)
        for row, ((w, h), color) in FITS.items():
            box, (px, py, pw, ph) = picture(a, row), place(a, row)
            want = [px + (pw - w) / 2, py + (ph - h) / 2, w, h]
            check(f"table-pictures.fitted.{row}", bool(box) and all(abs(b - v) <= 0.51 for b, v in zip(box, want)), {"box": box, "want": want})
            # A side that ends inside a pixel may color it or not.
            seen = screen.spread([px, py, pw, ph], color, lined(color))
            check(f"table-pictures.on-screen.{row}", bool(seen) and all(abs(s - v) <= 1 for s, v in zip(seen, want)), {"seen": seen, "want": want})
        for row in ("r0", "r1", "r2"):
            color, (x, y, w, h) = FITS[row][1], picture(a, row)
            ground, side = screen.at(x - 2, y), y + h / 2
            seen = {"corner": screen.at(x, y), "side": screen.at(x, side), "inside": screen.at(x + 2, side)}
            check(f"table-pictures.edge.{row}", near(seen["corner"], ground) and near(seen["side"], lined(color), 6) and near(seen["inside"], color, 6),
                  {**seen, "ground": ground, "picture": color, "line over it": lined(color)})
        rows = {r: (node(a, f"p-{r}")["bounds"][3], text_start(a, r)) for r in ("r0", "r1", "r4", "r5", "r6", "r8")}
        check("table-pictures.rows-unmoved", len({str(v) for v in rows.values()}) == 1 and rows["r8"][0] == 24, rows)
        check("table-pictures.no-picture-keeps-icon", picture(a, "r5") is None and inked(a, screen, "r5") and inked(a, screen, "r8") and not inked(a, screen, "r0"),
              {"r5": inked(a, screen, "r5"), "r8": inked(a, screen, "r8"), "r0": inked(a, screen, "r0")})
        refused = ["corrupt", "corrupt", "corrupt", "corrupt", "corrupt", "tooLarge", "tooLarge"]
        check("table-pictures.refused", (out(a, "refused") or "").split(",") == refused, out(a, "refused"))
        start = held(a)
        check("table-pictures.held-once", start["pictures"] == len(FITS), start)

        # One arrives: its record alone is sent.
        a.inspect.act("do-arrive")
        n = sent(a)
        screen = Screen(a)
        box = picture(a, "r7")
        check("table-pictures.arrives", bool(box) and box[2:] == [16, 8] and near(screen.at(box[0] + 8, box[1] + 4), BLUE) and n == 1, {"box": box, "records": n})

        # Another in a row's place, the first released in the same press.
        before = held(a)
        a.inspect.act("do-replace")
        n = sent(a)
        screen = Screen(a)
        box = picture(a, "r0")
        after = held(a)
        check("table-pictures.replaced", bool(box) and box[2:] == [8, 16] and near(screen.at(box[0] + 4, box[1] + 8), ORANGE) and n == 1, {"box": box, "records": n})
        check("table-pictures.replaced.first-is-gone", after["pictures"] == before["pictures"], {"before": before, "after": after})

        # Taken away: the icon again, in its place.
        a.inspect.act("do-remove")
        n = sent(a)
        screen = Screen(a)
        check("table-pictures.removed", picture(a, "r1") is None and inked(a, screen, "r1") and n == 1, {"box": picture(a, "r1"), "records": n})

        # The array written over after: nothing changes, and nothing is sent.
        a.inspect.act("do-scribble")
        n = sent(a)
        screen = Screen(a)
        box = picture(a, "r2")
        check("table-pictures.array-written-over", n == 0 and near(screen.at(box[0] + 8, box[1] + 8), GREEN), {"records": n, "color": screen.at(box[0] + 8, box[1] + 8)})

        # Released while it shows: still drawn. Its row sent again: the icon.
        a.inspect.act("do-release")
        a.inspect.idle(5)
        box = picture(a, "r3")
        shown = bool(box) and near(Screen(a).at(box[0] + 8, box[1] + 8), ORANGE)
        check("table-pictures.released.still-drawn", shown, {"box": box})
        for _ in range(2):
            click(a, "p-r3")
            click(a, "p-r5")
        a.inspect.idle(5)
        check("table-pictures.released.icon-again", picture(a, "r3") is None and inked(a, Screen(a), "r3") and a.p.poll() is None, {"box": picture(a, "r3")})

        # Selection and the keyboard over rows with pictures.
        click(a, "p-r0")
        check("table-pictures.click-selects", out(a, "selected") == "r0", out(a, "selected"))
        steps = []
        for i in range(1, 9):
            key("Down")
            steps.append(wait_for(lambda: out(a, "selected") == f"r{i}"))
        key("Up", "Up")
        check("table-pictures.arrows", all(steps) and wait_for(lambda: out(a, "selected") == "r6"), {"steps": steps, "then": out(a, "selected")})
        a.inspect.idle(5)
        box = picture(a, "r6")
        color = Screen(a).at(box[0] + 8, box[1] + 5)
        check("table-pictures.selected.keeps-colors", near(color, CYAN), color)
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
