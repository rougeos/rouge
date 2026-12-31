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
- `....words.NAME` (test/app/truncateWords.tsx, T1603): a name over two lines has the first line of
  the whole name, broken at its words (or between letters, where there are none to break at:
  Chinese, one long word), and the cut on the second, with as much before it as fits. Names in
  English, Korean and Chinese, and one long word.
- `tm.a11y.*`: the whole name stays the accessible name: of the text, the table's cell and the
  list's row.
- `tm.tip.*`: resting on a cut name in the table or the list shows the whole of it in a tooltip,
  after a tooltip's delay; moving along the name keeps it, leaving closes it, a text that is not cut
  shows none, and after a scroll under a still pointer the tooltip is that of the name now there.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/truncate-middle/, and the whole window with each tooltip, light and dark, in
the CI job's log folder (`build/ci-logs/truncate-middle/`), which a run keeps.
  python3 truncate_middle.py"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "truncate-middle")
LOGS = os.path.join(KIT, "..", "build", "ci-logs", "truncate-middle")
ONE, TWO = (f"North coast survey 2026 rev {i}.pdf" for i in (1, 2))
NAMES = ("one", "two", "marks", "hebrew")
KEPT = range(8, 32)
BOX_PT = 150
WORD_NAMES = ("rental", "remote", "korean", "chinese", "long")
WORD_KEPT = range(1, 13)
WORD_TEXTS = ("Rental agreement, signed copy.pdf", "Remote Connection Manager", "계약서 사본 최종 검토 결과 보고 rev 12.pdf",
              "季度销售报告最终审核版本内容汇总 rev 12.pdf", "Electroencephalographyresultsarchive.pdf")
WORD_BOX_PT = 96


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


def part_of(pic, top, rows):
    w, _, all_rows = pic[:3]
    return (w, rows, all_rows[top:top + rows])


def words():
    """A long name over two lines, in its own window."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "truncateWords.mjs"), size="1000x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        most = {}
        for name in WORD_NAMES:
            wide = {k: find(tree, f"tmw-{name}-{k}-w")["bounds"][2] for k in WORD_KEPT}
            most[name] = max((k for k in WORD_KEPT if wide[k] <= WORD_BOX_PT), default=None)
            check(f"tm.words.{name}.judged", most[name] not in (None, WORD_KEPT[-1]), {"kept": most[name], "widths": [round(wide[k], 1) for k in WORD_KEPT]})
        for dark in (False, True):
            look = "dark" if dark else "light"
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            a.inspect.snapshot(os.path.join(LOGS, f"words-{look}.png"))
            for name in WORD_NAMES:
                cut, whole, first = (picture(a, f"tmw-{name}{end}", look) for end in ("", "-whole", "-first"))
                line = picture(a, f"tmw-{name}-{most[name] or 1}", look)
                # A box is a padding, its lines and a padding: of one line in `line`, two in `cut`.
                pad = round(cut[1] * 4 / find(a.tree(), f"tmw-{name}")["bounds"][3])
                tall = line[1] - 2 * pad
                off = {
                    "written_first": differing(part_of(first, pad, tall), part_of(whole, pad, tall)),
                    "first": differing(part_of(cut, pad, tall), part_of(whole, pad, tall)),
                    "second": differing(part_of(cut, pad + tall, tall), part_of(line, pad, tall)),
                }
                check(f"tm.{look}.words.{name}", cut[1] == whole[1] == 2 * tall + 2 * pad and set(off.values()) == {0},
                      {"kept": most[name], "pixels_differing": off, "heights": [cut[1], whole[1], line[1]]})
        # A cut is in what is drawn alone: the tree has each name whole.
        said = json.dumps(a.tree(), ensure_ascii=False)
        check("tm.a11y.words", all(n in said for n in WORD_TEXTS), [n for n in WORD_TEXTS if n not in said])
    finally:
        a.stop()


def says(tree, id, want):
    n = find(tree, id) or {}
    return want in json.dumps(n, ensure_ascii=False), [n.get("role"), n.get("label"), n.get("value")]


def tip(a, id):
    """The name the tooltip `id` shows, or None."""
    n = find(a.tree(), id) or {}
    return n.get("label") if n.get("role") == "tooltip" else None


def tips(a):
    """The tooltip of a cut name, in the table and in the list, with the pointer itself."""
    for what, id in (("table", "tm-table-two-name"), ("list", "tm-list-two")):
        x, y = centre(a, id)
        pointer("move", 5, 5)
        time.sleep(0.6)  # past the time in which a tooltip would follow another at once
        pointer("move", int(x), int(y))
        time.sleep(0.3)
        early = tip(a, f"tm-{what}-tip")
        time.sleep(1)
        rested = tip(a, f"tm-{what}-tip")
        for look in ("dark", "light"):
            a.inspect.call("appearance", dark=look == "dark")
            time.sleep(0.4)
            a.inspect.snapshot(os.path.join(LOGS, f"tip-{what}-{look}.png"))
        pointer("move", int(x) + 6, int(y))
        time.sleep(0.15)
        along = tip(a, f"tm-{what}-tip")
        # Whole rows (24 pt each): the pointer is over a name again, not between two.
        a.inspect.call("scroll", id=f"tm-{what}-list", y=12 * 24)
        time.sleep(0.8)
        scrolled = tip(a, f"tm-{what}-tip")
        a.inspect.call("scroll", id=f"tm-{what}-list", y=0)
        pointer("move", 5, 5)
        time.sleep(0.4)
        left = tip(a, f"tm-{what}-tip")
        check(f"tm.tip.{what}", early is None and rested == along == TWO and (scrolled or "").startswith("South coast") and left is None,
              {"early": early, "rested": rested, "along": along, "scrolled": scrolled, "left": left})
    x, y = centre(a, "tm-table-two-kind")
    pointer("move", int(x), int(y))
    time.sleep(1.3)
    check("tm.tip.not-cut", tip(a, "tm-table-tip") is None, tip(a, "tm-table-tip"))
    pointer("move", 5, 5)
    time.sleep(0.4)


def main():
    os.makedirs(SHOTS, exist_ok=True)
    os.makedirs(LOGS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "truncateMiddle.mjs"), size="1000x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        for id in ("tm-one-text", "tm-clamp-one-text", "tm-table-one-name", "tm-list-one"):
            check(f"tm.a11y.{id}", *says(tree, id, ONE))
        tips(a)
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
    words()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
