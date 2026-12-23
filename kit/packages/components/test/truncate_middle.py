#!/usr/bin/env python3
"""Middle truncation (`truncate-middle`; packages/style/README.md, "Middle truncation"; T861), read
from pictures of test/app/truncateMiddle.tsx's boxes, in light and in dark. The app draws each name
cut by the renderer, and beside it every cut it could have made, written out as plain text by
Intl.Segmenter's letters: K letters kept, half on each side of the ellipsis.

- `tm.<appearance>.<name>.cut`: the cut name is the same picture as the longest of those texts that
  fits its box. So it keeps both ends, as much of the name as there is room for, and is cut between
  whole letters: names with joined emoji, a skin tone, a flag and separate accents (`marks`), and a
  Hebrew one (`hebrew`).
- `....tells-apart`: two revisions of one file are different pictures; with `truncate` they are the
  same one, which is what this is for.
- `....fits`: a name that fits is the same picture as with no truncation.
- `....clamp`: with line-clamp-2 the name takes two lines. The first is the one drawn with
  line-clamp-2 alone, the same for both revisions; the second holds the cut, and differs.
- `....table`, `....list`: a table's column with `cut: "middle"` and a list with
  `titleCut="middle"` draw the two revisions differently, and two names that differ only in their
  extension.
- `tm.a11y.*`: the whole name stays the accessible name: of the text, the table's cell and the
  list's row.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/truncate-middle/.
  python3 truncate_middle.py"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from behaviour import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "truncate-middle")
ONE = "North coast survey 2026 rev 1.pdf"
NAMES = ("one", "two", "marks", "hebrew")
KEPT = range(8, 32)
BOX_PT = 150


def picture(a, id, look):
    p = os.path.join(SHOTS, f"{id}-{look}.png")
    a.inspect.call("snapshot", path=p, id=id)
    return C.read_png(p)


def differing(p, q):
    """Pixels that differ by more than 8 levels; -1 when the sizes do."""
    if (p[0], p[1]) != (q[0], q[1]):
        return -1
    return sum(max(abs(x[i] - y[i]) for i in range(3)) > 8 for r, s in zip(p[2], q[2]) for x, y in zip(r, s))


def halves(pic):
    """A picture of two lines of text, as two pictures of one."""
    w, h, rows = pic[:3]
    return [(w, h // 2, rows[:h // 2]), (w, h // 2, rows[h - h // 2:])]


def is_inked(pic):
    ground = pic[2][0][0]
    return any(max(abs(px[i] - ground[i]) for i in range(3)) > 60 for row in pic[2] for px in row)


def says(tree, id, want):
    n = find(tree, id) or {}
    return want in json.dumps(n, ensure_ascii=False), [n.get("role"), n.get("label"), n.get("value")]


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "truncateMiddle.mjs"), size="1000x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        for id in ("tm-one-text", "tm-clamp-one-text", "tm-table-one-name", "tm-list-one"):
            check(f"tm.a11y.{id}", *says(tree, id, ONE))
        # The most letters whose text fits the box, by the text's own width.
        most = {}
        for name in NAMES:
            wide = {k: find(tree, f"tm-{name}-{k}-w")["bounds"][2] for k in KEPT}
            most[name] = max((k for k in KEPT if wide[k] <= BOX_PT), default=None)
            check(f"tm.{name}.judged", most[name] not in (None, KEPT[-1]), {"kept": most[name], "widths": [round(wide[k], 1) for k in KEPT]})
        for dark in (False, True):
            look = "dark" if dark else "light"
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            for name in NAMES:
                k = most[name]
                cut = picture(a, f"tm-{name}", look)
                off = {j: differing(cut, picture(a, f"tm-{name}-{j}", look)) for j in (k - 1, k, k + 1) if j in KEPT}
                check(f"tm.{look}.{name}.cut", off[k] == 0, {"kept": k, "pixels_differing": off})
            pair = lambda x, y: differing(picture(a, x, look), picture(a, y, look))  # noqa: E731
            check(f"tm.{look}.tells-apart", pair("tm-one", "tm-two") > 0 and pair("tm-end-one", "tm-end-two") == 0,
                  {"middle": pair("tm-one", "tm-two"), "end": pair("tm-end-one", "tm-end-two")})
            check(f"tm.{look}.fits", pair("tm-fits", "tm-fits-plain") == 0, pair("tm-fits", "tm-fits-plain"))
            one, two, whole = (halves(picture(a, id, look)) for id in ("tm-clamp-one", "tm-clamp-two", "tm-clamp-end-one"))
            first = [differing(p[0], whole[0]) for p in (one, two)]
            second = [differing(one[1], two[1]), differing(one[1], whole[1])]
            check(f"tm.{look}.clamp", all(map(is_inked, (*one, *two))) and first == [0, 0] and min(second) > 0
                  and pair("tm-clamp-end-one", "tm-clamp-end-two") == 0, {"first_lines_off_the_whole_one": first, "second_lines": second})
            for what, row in (("table", "tm-table-{}-name"), ("list", "tm-list-{}")):
                apart = [pair(row.format("two"), row.format(other)) for other in ("one", "text")]
                check(f"tm.{look}.{what}", min(apart) > 0, {"revision, extension": apart})
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
