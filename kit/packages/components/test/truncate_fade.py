#!/usr/bin/env python3
"""Fade truncation (`truncate-fade`; packages/style/README.md, "Fade truncation"; T315), read from
pictures of test/app/truncateFade.tsx's rows, on an opaque ground and on a translucent one, in
light and in dark. In each row picture the padding above the text gives the ground column by
column, and a column's ink is how far its text rows stray from that ground (so a color laid over
the text in place of a fade shows as ink on the translucent ground, where it is not the ground's).

- `tf.<ground>.<appearance>.fade`: the cut title, against the same title drawn whole and clipped
  hard (tf-ref): before the fade the two are the same; over the fade the cut one's ink falls, and
  in its last device pixel it is gone (the ground shows, within a few levels).
- `....curve`: column by column, the cut title's ink over the whole one's is the fade's alpha: it
  must follow the eased ramp (smoothstep) over 1.5 times the text's size (14 pt: 21 pt) from the
  end, within 0.03, and over 32 pt with truncate-fade-8.
- `....no-ellipsis`: the cut title is not the ellipsis title (that one keeps ink at its end).
- `....fits`: a title that fits, with truncate-fade, is the same picture as without it; so is one
  in a box exactly as wide as itself (`....just`).
- `....rtl`: a Hebrew title fades at its left and keeps its right (its start) at full ink.
- `....clamp`: a two-line clamp with truncate-fade shows two lines; the first ends at full ink,
  the second fades out at its own end (its last inked column nearly gone); a Hebrew one's second
  line fades at its left; a title that fits in two lines is the same picture as the same clamp
  without the fade.
- `tf.a11y.*`: the whole string stays the text's accessible name, cut or not, faded or not.
- `names.<ground>.<appearance>.<control>.<row>`: in List (one line, its first row selected in the
  accent, and two lines), Sidebar and Table, a name too long fades at its end (the last inked
  columns of each of its lines at under half the line's ink), a Hebrew one at its left, and one
  that fits has full ink at both ends. At scale 1 the last columns that still show ink are a fade's
  at 0.13 to 0.41 of the line's, by the letter that falls there; cut with an ellipsis, 0.8 or more. `names.a11y.*`: the whole name is what a screen reader has of each row.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/truncate-fade/.
  python3 truncate_fade.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "truncate-fade")
LONG = "A title much too long for its row"
HEBREW = "כותרת ארוכה מדי בשביל השורה שלה"
CLAMPED = f"{LONG}, wrapped onto a second line and then cut short"
ROW_PT = 160
PAD_PT = 4
SIZE_PT = 14


def picture(a, id, name):
    p = os.path.join(SHOTS, f"{name}.png")
    a.inspect.call("snapshot", path=p, id=id)
    return C.read_png(p)


def ink(pic, scale):
    """Per column, the most any text row strays from the ground (the padding's row above it)."""
    w, h, rows = pic
    pad = int(PAD_PT * scale)
    ground = rows[max(0, pad // 2)]
    out = []
    for x in range(w):
        g = ground[x]
        out.append(max(max(abs(rows[y][x][i] - g[i]) for i in range(3)) for y in range(pad, h - pad)))
    return out


def line_ends(pic, scale, gap=0):
    """Per band of inked rows (a line of text): the ink of its first and last inked columns, as
    the most of the few columns at each end of its ink, against the line's most. Bands no more than
    `gap` rows apart are one line: a descender that has faded can stand off from its letter."""
    w, h, rows = pic
    ground = rows[0]
    def px_ink(y, x):
        return max(abs(rows[y][x][i] - ground[x][i]) for i in range(3))
    inked = [max(px_ink(y, x) for x in range(w)) > 60 for y in range(h)]
    bands, y = [], 0
    while y < h:
        if inked[y]:
            y0 = y
            while y < h and inked[y]:
                y += 1
            if bands and y0 - bands[-1][1] <= gap:
                y0 = bands.pop()[0]
            bands.append((y0, y))
        y += 1
    out = []
    edge = max(3, int(3 * scale))
    for y0, y1 in bands:
        col = [max(px_ink(y, x) for y in range(y0, y1)) for x in range(w)]
        xs = [x for x in range(w) if col[x] > 20]
        if not xs:
            continue
        top = max(col)
        first, last = xs[0], xs[-1]
        out.append((round(max(col[first:first + edge]) / top, 2), round(max(col[last - edge + 1:last + 1]) / top, 2)))
    return out


def off_curve(cut, ref, fade_px):
    """The most the cut title's ink over the whole one's strays from the eased ramp of `fade_px`
    ending at the last column, over the columns where the whole one has real ink and the ramp is
    under way (or just before it), and how many columns that was."""
    w, worst, n = len(cut), 0.0, 0
    for x in range(w):
        d = w - x - 0.5
        if ref[x] > 100 and d < 1.3 * fade_px:
            t = min(1.0, d / fade_px)
            worst, n = max(worst, abs(cut[x] / ref[x] - t * t * (3 - 2 * t))), n + 1
    return round(worst, 3), n


def same(p, q):
    if (p[0], p[1]) != (q[0], q[1]):
        return -1
    n = 0
    for r1, r2 in zip(p[2], q[2]):
        for a, b in zip(r1, r2):
            if max(abs(a[i] - b[i]) for i in range(3)) > 8:
                n += 1
    return n


def rows_of(a, ground, look):
    sfx = "" if ground == "opaque" else "-glass"
    tag = f"{ground}.{look}"
    pics = {k: picture(a, f"tf-{k}{sfx}", f"{k}-{tag}") for k in ("cut", "ref", "ellipsis", "fits", "fits-plain", "just", "just-plain", "rtl", "long", "clamp", "clamp-rtl", "clamp-fits", "clamp-fits-plain")}
    scale = pics["cut"][0] / ROW_PT
    cut, ref, ell, rtl, lng = (ink(pics[k], scale) for k in ("cut", "ref", "ellipsis", "rtl", "long"))
    w = len(cut)
    end = max(1, int(scale))
    fade_px = 1.5 * SIZE_PT * scale
    before = [x for x in range(int(w - 1.1 * fade_px)) if ref[x] > 80]
    agree = max((abs(cut[x] - ref[x]) for x in before), default=999)
    check(f"tf.{tag}.fade", agree <= 12 and max(cut[w - end:]) <= 10 and max(ref[int(w - fade_px):]) > 80,
          {"before_diff": agree, "last_px_ink": max(cut[w - end:]), "ref_ink_in_fade": max(ref[int(w - fade_px):])})
    (dev, n), (dev_long, n_long) = off_curve(cut, ref, fade_px), off_curve(lng, ref, 32 * scale)
    check(f"tf.{tag}.curve", dev <= 0.03 and dev_long <= 0.03 and n >= 8 and n_long >= 12,
          {"fade_pt": 1.5 * SIZE_PT, "off_curve": dev, "columns": n, "long_fade_pt": 32, "long_off_curve": dev_long, "long_columns": n_long})
    check(f"tf.{tag}.no-ellipsis", max(ell[int(w - fade_px * 0.6):]) > 80 and max(cut[int(w - fade_px * 0.25):]) < 0.5 * max(ell[int(w - fade_px * 0.6):]),
          {"ellipsis_end_ink": max(ell[int(w - fade_px * 0.6):]), "cut_end_ink": max(cut[int(w - fade_px * 0.25):])})
    diff = same(pics["fits"], pics["fits-plain"])
    check(f"tf.{tag}.fits", diff == 0, {"pixels_differing": diff})
    diff = same(pics["just"], pics["just-plain"])
    check(f"tf.{tag}.just", diff == 0, {"pixels_differing": diff})
    left, right = max(rtl[:end]), max(rtl[int(w - fade_px):])
    check(f"tf.{tag}.rtl", left <= 10 and right > 80 and max(rtl[:int(fade_px * 0.25)]) < 0.6 * right,
          {"first_px_ink": left, "right_ink": right, "left_quarter_ink": max(rtl[:int(fade_px * 0.25)])})
    ends, ends_rtl = line_ends(pics["clamp"], scale), line_ends(pics["clamp-rtl"], scale)
    fits = same(pics["clamp-fits"], pics["clamp-fits-plain"])
    check(f"tf.{tag}.clamp", len(ends) == 2 and ends[0][1] >= 0.6 and ends[1][1] <= 0.3
          and len(ends_rtl) == 2 and ends_rtl[0][0] >= 0.6 and ends_rtl[1][0] <= 0.3 and fits == 0,
          {"lines_first_last_ink": ends, "rtl": ends_rtl, "fits_pixels_differing": fits})


def cropped(pic, scale):
    """A row's picture without its rounded corners: 4 points off each side, 3 off top and bottom."""
    w, h, rows = pic
    x, y = int(4 * scale), int(3 * scale)
    return w - 2 * x, h - 2 * y, [r[x:w - x] for r in rows[y:h - y]]


CONTROLS = {"list": 1, "two": 2, "side": 1, "table": 1}


def names_of(a, ground, look, scale):
    sfx = "" if ground == "opaque" else "-glass"
    for control, lines in CONTROLS.items():
        for row in ("long", "he", "short"):
            pic = picture(a, f"names-{control}{sfx}-{row}", f"names-{control}-{row}-{ground}.{look}")
            ends = line_ends(cropped(pic, scale), scale, gap=max(1, int(scale)))
            if row == "long":
                good = all(first >= 0.6 and last <= 0.5 for first, last in ends)
            elif row == "he":
                good = all(first <= 0.5 and last >= 0.6 for first, last in ends)
            else:
                good = all(first >= 0.6 and last >= 0.6 for first, last in ends)
            check(f"names.{ground}.{look}.{control}.{row}", len(ends) == lines and good, {"first_last_ink": ends})


def said(node):
    """Every label and value under a node of the tree, itself included."""
    out = {node.get("label"), node.get("value")}
    for c in node.get("children", []):
        out |= said(c)
    return out


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "truncateFade.mjs"), size="1300x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        for id, want in (("tf-cut-text", LONG), ("tf-rtl-text", HEBREW), ("tf-ellipsis-text", LONG), ("tf-cut-text-glass", LONG), ("tf-clamp-text", CLAMPED)):
            n = find(tree, id) or {}
            check(f"tf.a11y.{id}", n.get("label") == want or n.get("value") == want, [n.get("role"), n.get("label"), n.get("value")])
        for control in CONTROLS:
            for row, name in (("long", LONG), ("he", HEBREW), ("short", "Short")):
                n = find(tree, f"names-{control}-{row}") or {}
                check(f"names.a11y.{control}.{row}", name in said(n), sorted(str(x) for x in said(n)))
        scale = picture(a, "tf-cut", "scale")[0] / ROW_PT
        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            for ground in ("opaque", "glass"):
                rows_of(a, ground, "dark" if dark else "light")
                names_of(a, ground, "dark" if dark else "light", scale)
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
