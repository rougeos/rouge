#!/usr/bin/env python3
"""The edge fade (`edge-fade-*`; packages/style/README.md, "Edge fade"; T315), read from pictures of
test/app/edgeFade.tsx's boxes, on an opaque ground and on a translucent one, in light and in dark.
Each box sits in a slot padded 4 pt above and below: the padding gives the ground column by
column. A bar's cover in a column is how far it moves a pixel from the ground toward the bar's
color (black, or white in dark), 0 to 1: the alpha the fade left it, on either ground (a color
laid over the content in place of a fade would show on the translucent one).

- `ef.<ground>.<appearance>.end`: a bar with edge-fade-e-6 is whole, then its cover follows the
  eased ramp (smoothstep) over its last 24 pt within 0.04, and is gone at the edge.
- `....inset`: with edge-fade-inset-e-10 the last 40 pt show the ground, and the ramp ends there.
- `....band`: with edge-fade-band-e-b-5 over three bars, the two above the band run whole to the
  edge, the bottom one fades and is inset as `....inset`.
- `....straddle`: the same classes over one bar 60 pt tall, whose centre is above the band: it is
  one piece and is not faded at all, down to its bottom rows, which lie within the band. This is
  the band's stated limit, kept in view.
- `....text`: the notification case, three one-line texts: the first two are the same picture as
  without the fade (clipped plainly at the box); the last shows the ground over the last 40 pt
  and matches the plain one before the fade.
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


def cover(pic, scale, bar, y0=None, y1=None):
    """Per column, the bar's cover over rows `y0..y1` (device px; the content between the
    padding by default): the most, over those rows, of how far a pixel lies from the ground
    toward `bar`, on the channel where they differ most."""
    w, h, rows = pic
    pad = int(PAD_PT * scale)
    ground = rows[max(0, pad // 2)]
    lo, hi = (pad if y0 is None else y0), (h - pad if y1 is None else y1)
    out = []
    for x in range(w):
        g = ground[x]
        c = max(range(3), key=lambda i: abs(bar[i] - g[i]))
        span = (bar[c] - g[c]) or 1
        out.append(max(min(1.0, max(0.0, (rows[y][x][c] - g[c]) / span)) for y in range(lo, hi)))
    return out


def ramp(col, scale, end_px):
    """How far a bar's cover strays from the eased ramp of FADE_PT ending at column `end_px`,
    over the ramp and a little before."""
    fade = FADE_PT * scale
    worst = 0.0
    for x in range(int(end_px - 1.3 * fade), int(end_px)):
        if x < 0:
            continue
        t = min(1.0, max(0.0, (end_px - x - 0.5) / fade))
        worst = max(worst, abs(col[x] - t * t * (3 - 2 * t)))
    return round(worst, 3)


def ink_bands(pic, scale):
    """The bands of rows with ink (lines of text), as (first, past last) row."""
    w, h, rows = pic
    pad = int(PAD_PT * scale)
    ground = rows[max(0, pad // 2)]
    inked = [max(max(abs(rows[y][x][i] - ground[x][i]) for i in range(3)) for x in range(w)) > 60 for y in range(h)]
    bands, y = [], 0
    while y < h:
        if inked[y]:
            y0 = y
            while y < h and inked[y]:
                y += 1
            bands.append((y0, y))
        y += 1
    return bands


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
    bar = (255, 255, 255) if look == "dark" else (0, 0, 0)
    pics = {k: picture(a, f"ef-{k}{sfx}", f"{k}-{tag}") for k in ("end", "inset", "band", "straddle", "text", "text-plain")}
    scale = pics["end"][0] / BOX_PT
    w = pics["end"][0]
    pad, inset = int(PAD_PT * scale), INSET_PT * scale

    col = cover(pics["end"], scale, bar)
    check(f"ef.{tag}.end", ramp(col, scale, w) <= 0.04 and min(col[:w // 2]) >= 0.97 and col[-1] <= 0.05,
          {"off_ramp": ramp(col, scale, w), "least_cover_first_half": round(min(col[:w // 2]), 3), "edge_cover": round(col[-1], 3)})

    col = cover(pics["inset"], scale, bar)
    clear = max(col[int(w - inset):])
    check(f"ef.{tag}.inset", ramp(col, scale, w - inset) <= 0.04 and clear <= 0.02,
          {"off_ramp": ramp(col, scale, w - inset), "cover_in_inset": round(clear, 3)})

    band_top = pad + int((60 - BAND_PT) * scale)
    above = cover(pics["band"], scale, bar, pad, band_top - 1)
    below = cover(pics["band"], scale, bar, band_top + 1, pad + int(60 * scale))
    check(f"ef.{tag}.band", min(above) >= 0.97 and ramp(below, scale, w - inset) <= 0.04 and max(below[int(w - inset):]) <= 0.02,
          {"above_least_cover": round(min(above), 3), "band_off_ramp": ramp(below, scale, w - inset), "band_cover_in_inset": round(max(below[int(w - inset):]), 3)})

    # One bar 60 pt tall whose bottom 20 pt lie in the band: judged by its centre, it is outside,
    # so even its rows within the band run to the edge.
    bottom = cover(pics["straddle"], scale, bar, band_top + 1, pad + int(60 * scale))
    check(f"ef.{tag}.straddle", min(bottom) >= 0.97,
          {"in_band_rows_least_cover": round(min(bottom), 3), "note": "one piece straddling the band's edge is judged by its centre"})

    lines = ink_bands(pics["text"], scale)
    plain = ink_bands(pics["text-plain"], scale)
    ok = len(lines) == 3 and lines == plain
    if ok:
        top = lines[2][0] - 1
        upper = same_rows(pics["text"], pics["text-plain"], 0, top)
        y0, y1 = lines[2]
        def line_ink(pic):
            gr = pic[2][max(0, pad // 2)]
            return [max(max(abs(pic[2][y][x][i] - gr[x][i]) for i in range(3)) for y in range(y0, y1)) for x in range(w)]
        last, last_plain = line_ink(pics["text"]), line_ink(pics["text-plain"])
        before = int(w - inset - 1.2 * FADE_PT * scale)
        lead = max(abs(last[x] - last_plain[x]) for x in range(before))
        in_inset = max(last[int(w - inset):])
        ok = upper == 0 and in_inset <= 3 and lead <= 8 and max(last_plain[int(w - inset):]) > 100
        info = {"upper_lines_pixels_differing": upper, "last_line_ink_in_inset": in_inset, "last_line_diff_before_fade": lead}
    else:
        info = {"lines": lines, "plain_lines": plain}
    check(f"ef.{tag}.text", ok, info)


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
