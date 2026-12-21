#!/usr/bin/env python3
"""The edge fade (`edge-fade-*`; packages/style/README.md, "Edge fade"; T315), read from pictures of
test/app/edgeFade.tsx's boxes, on an opaque ground and on a translucent one, in light and in dark.
Each box sits in a slot padded 4 pt above and below: the padding gives the ground column by
column, and a column's ink is how far the box's rows stray from it (so a color laid over the
content in place of a fade shows as ink on the translucent ground).

- `ef.<ground>.<appearance>.end`: a bar with edge-fade-e-6 follows the eased ramp (smoothstep)
  over its last 24 pt, within 0.03 of the bar's full ink, and is gone at the edge.
- `....inset`: with edge-fade-inset-e-10 the last 40 pt show the ground, and the ramp ends there.
- `....band`: with edge-fade-band-e-b-5 over three bars, the two above the band run to the edge at
  full ink, the bottom one fades and is inset as `....inset`.
- `....straddle`: the same classes over one bar 60 pt tall, whose centre is above the band: it is
  one piece and is not faded at all, down to its bottom rows, which lie within the band. This is
  the band's stated limit, kept in view.
- `....text`: the notification case on a text: its first two lines are the same picture as the
  text without the fade; its last line shows the ground over the last 40 pt and matches the plain
  text before the fade.
- `ef.a11y.text`: the faded line's accessible name is its whole text.
Linux, in the headless session (tests/lib/session.sh), at the session's scale.
Pictures: tests/results/edge-fade/.
  python3 edge_fade.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, find  # noqa: E402
from behaviour import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "edge-fade")
LAST = "Open it to see what changed in the build"
BOX_PT, PAD_PT, FADE_PT, INSET_PT, BAND_PT = 160, 4, 24, 40, 20


def picture(a, id, name):
    p = os.path.join(SHOTS, f"{name}.png")
    a.inspect.call("snapshot", path=p, id=id)
    return C.read_png(p)


def ink(pic, scale, y0=None, y1=None):
    """Per column, the most the rows `y0..y1` (device px; the content between the padding by
    default) stray from the ground (the padding's row above)."""
    w, h, rows = pic
    pad = int(PAD_PT * scale)
    ground = rows[max(0, pad // 2)]
    lo, hi = (pad if y0 is None else y0), (h - pad if y1 is None else y1)
    return [max(max(abs(rows[y][x][i] - ground[x][i]) for i in range(3)) for y in range(lo, hi)) for x in range(w)]


def ramp(col, scale, end_px):
    """How far a bar's ink strays from the eased ramp of FADE_PT ending at column `end_px`,
    against its full ink (the median of its first quarter), over the ramp and a little before."""
    w, fade = len(col), FADE_PT * scale
    full = sorted(col[:w // 4])[w // 8] or 1
    worst = 0.0
    for x in range(int(end_px - 1.3 * fade), int(end_px)):
        if x < 0:
            continue
        t = min(1.0, max(0.0, (end_px - x - 0.5) / fade))
        worst = max(worst, abs(col[x] / full - t * t * (3 - 2 * t)))
    return round(worst, 3), full


def same_rows(p, q, y0, y1):
    n = 0
    for y in range(y0, y1):
        for a, b in zip(p[2][y], q[2][y]):
            if max(abs(a[i] - b[i]) for i in range(3)) > 8:
                n += 1
    return n


def boxes(a, ground, look):
    sfx = "" if ground == "opaque" else "-glass"
    tag = f"{ground}.{look}"
    pics = {k: picture(a, f"ef-{k}{sfx}", f"{k}-{tag}") for k in ("end", "inset", "band", "straddle", "text", "text-plain")}
    scale = pics["end"][0] / BOX_PT
    w = pics["end"][0]
    pad, inset = int(PAD_PT * scale), INSET_PT * scale

    col = ink(pics["end"], scale)
    dev, full = ramp(col, scale, w)
    check(f"ef.{tag}.end", dev <= 0.03 and col[-1] <= 0.05 * full, {"off_ramp": dev, "full_ink": full, "edge_ink": col[-1]})

    col = ink(pics["inset"], scale)
    dev, full = ramp(col, scale, w - inset)
    clear = max(col[int(w - inset):])
    check(f"ef.{tag}.inset", dev <= 0.03 and clear <= 3, {"off_ramp": dev, "ink_in_inset": clear})

    band_top = pad + int((60 - BAND_PT) * scale)
    above = ink(pics["band"], scale, pad, band_top - 1)
    below = ink(pics["band"], scale, band_top + 1, pad + int(60 * scale))
    dev, full = ramp(below, scale, w - inset)
    check(f"ef.{tag}.band", min(above[-int(inset):]) >= 0.9 * max(above) and dev <= 0.03 and max(below[int(w - inset):]) <= 3,
          {"above_ink_at_edge": min(above[-int(inset):]), "above_full": max(above), "band_off_ramp": dev, "band_ink_in_inset": max(below[int(w - inset):])})

    bottom = ink(pics["straddle"], scale, band_top + 1, pad + int(60 * scale))
    check(f"ef.{tag}.straddle", min(bottom) >= 0.9 * max(bottom),
          {"in_band_rows_least_ink": min(bottom), "most": max(bottom), "note": "one piece straddling the band's edge is judged by its centre"})

    h = pics["text"][1]
    line_top = h - pad - int(BAND_PT * scale)
    upper = same_rows(pics["text"], pics["text-plain"], 0, line_top)
    last = ink(pics["text"], scale, line_top, h - pad)
    last_plain = ink(pics["text-plain"], scale, line_top, h - pad)
    before = int(w - inset - 1.2 * FADE_PT * scale)
    lead = max((abs(last[x] - last_plain[x]) for x in range(before)), default=999)
    check(f"ef.{tag}.text", upper == 0 and max(last[int(w - inset):]) <= 3 and lead <= 8,
          {"upper_lines_pixels_differing": upper, "last_line_ink_in_inset": max(last[int(w - inset):]), "last_line_diff_before_fade": lead})


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "edgeFade.mjs"), size="900x760")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        n = find(a.tree(), "ef-text-last") or {}
        check("ef.a11y.text", (n.get("label") or n.get("value") or "") == LAST, [n.get("role"), n.get("label"), n.get("value")])
        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            for ground in ("opaque", "glass"):
                boxes(a, ground, "dark" if dark else "light")
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
