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
- `....fits`: a title that fits, with truncate-fade, is the same picture as without it.
- `....rtl`: a Hebrew title fades at its left and keeps its right (its start) at full ink.
- `....clamp`: a two-line clamp with truncate-fade is drawn (two lines of ink): the fade on a
  clamped text's last line is the second stage.
- `tf.a11y.*`: the whole string stays the text's accessible name, cut or not, faded or not.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/truncate-fade/.
  python3 truncate_fade.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from behaviour import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "truncate-fade")
LONG = "A title much too long for its row"
HEBREW = "כותרת ארוכה מדי בשביל השורה שלה"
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


def lines_inked(pic, scale):
    """How many separate bands of rows carry ink (lines of text)."""
    w, h, rows = pic
    ground = rows[0]
    inked = [max(max(abs(rows[y][x][i] - ground[x][i]) for i in range(3)) for x in range(w)) > 60 for y in range(h)]
    bands, prev = 0, False
    for v in inked:
        if v and not prev:
            bands += 1
        prev = v
    return bands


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
    pics = {k: picture(a, f"tf-{k}{sfx}", f"{k}-{tag}") for k in ("cut", "ref", "ellipsis", "fits", "fits-plain", "rtl", "long", "clamp")}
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
    left, right = max(rtl[:end]), max(rtl[int(w - fade_px):])
    check(f"tf.{tag}.rtl", left <= 10 and right > 80 and max(rtl[:int(fade_px * 0.25)]) < 0.6 * right,
          {"first_px_ink": left, "right_ink": right, "left_quarter_ink": max(rtl[:int(fade_px * 0.25)])})
    check(f"tf.{tag}.clamp", lines_inked(pics["clamp"], scale) == 2, {"lines": lines_inked(pics["clamp"], scale)})


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "truncateFade.mjs"), size="900x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        tree = a.tree()
        for id, want in (("tf-cut-text", LONG), ("tf-rtl-text", HEBREW), ("tf-ellipsis-text", LONG), ("tf-cut-text-glass", LONG)):
            n = find(tree, id) or {}
            check(f"tf.a11y.{id}", n.get("label") == want or n.get("value") == want, [n.get("role"), n.get("label"), n.get("value")])
        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            for ground in ("opaque", "glass"):
                rows_of(a, ground, "dark" if dark else "light")
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
