"""The toolbar's title and subtitle, read from the pixels drawn (T166): the gap between the title's
ink and the subtitle's, and the pair centred on the line of the bar's controls. Used by
behaviour.py (the desktop part); run alone it prints what it measured:

    python3 toolbar_title.py [--out DIR]    # in the headless session (tests/lib/session.sh)

The title and the subtitle are found as runs of ink rows inside the title's box, against its
background: the title's baseline is the last row of its ink ("Files" has no descender), the
subtitle's cap height the first row of its ink ("3 Items"). The title alone ("Notes", in the
test app's last row) is checked to sit centred on its bar's controls as the pair does. Distances are in points: rows are
divided by the picture's scale. A picture at scale 1 is read to the whole pixel, so the checks
allow a pixel."""
import json, os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402

# The gap between the title's baseline and the subtitle's cap height (Toolbar.tsx), in points: 4 on
# the lines before D98 (T166); 2 on macOS's lines with the same margin, the pair the owner said
# needs a tweak, whose candidates are in "Toolbar title: under macOS's lines (compare)" (T212).
GAP = 2.0


def walk(n, acc=None):
    acc = [] if acc is None else acc
    acc.append(n)
    for c in n.get("children", []):
        walk(c, acc)
    return acc


def ink_runs(img, box, scale):
    """Runs of rows (in picture pixels) that hold ink inside `box` (points), against the colour
    at the box's top start corner."""
    x0, y0, w, h = (int(round(v * scale)) for v in box)
    px = img.load()
    bg = px[x0 + 1, y0 + 1]
    rows = []
    for y in range(y0, y0 + h):
        ink = max(sum(abs(a - b) for a, b in zip(px[x, y][:3], bg[:3])) for x in range(x0, x0 + w))
        rows.append(ink > 45)
    runs, start = [], None
    for i, r in enumerate(rows + [False]):
        if r and start is None:
            start = i
        elif not r and start is not None:
            runs.append((y0 + start, y0 + i - 1))
            start = None
    return runs


def measure(a, title_id, control_id, out_dir=None, name="toolbar"):
    """The pair's numbers, in points from the window's top: ink rows, line boxes, the gap and
    the centres."""
    from PIL import Image
    t = a.tree()
    blk = find(t, title_id)
    ctl = find(t, control_id)
    lines = [n["bounds"] for n in walk(blk) if n is not blk and n.get("bounds")]
    d = out_dir or tempfile.mkdtemp(prefix="kit-tbtitle-")
    p = os.path.join(d, f"{name}.png")
    a.inspect.call("snapshot", path=p)
    img = Image.open(p).convert("RGB")
    win = t.get("bounds") or [0, 0, img.width, img.height]
    scale = img.width / win[2]
    runs = ink_runs(img, blk["bounds"], scale)
    pt = lambda v: round(v / scale, 2)
    r = {"scale": scale, "block": blk["bounds"], "control": ctl["bounds"], "lines": lines,
         "ink": [[pt(a_), pt(b + 1)] for a_, b in runs], "picture": p}
    c_mid = ctl["bounds"][1] + ctl["bounds"][3] / 2
    if len(runs) >= 2:
        top, base = runs[0][0] / scale, (runs[0][1] + 1) / scale
        cap, bottom = runs[-1][0] / scale, (runs[-1][1] + 1) / scale
        r.update(gap=round(cap - base, 2), pair=round(bottom - top, 2), centre_off=round((top + bottom) / 2 - c_mid, 2))
    elif runs:
        top, bottom = runs[0][0] / scale, (runs[0][1] + 1) / scale
        r.update(pair=round(bottom - top, 2), centre_off=round((top + bottom) / 2 - c_mid, 2))
    return r


def title_checks(a, check, out_dir=None):
    """The pair: the gap, and centred on the controls' line within a pixel; the title alone
    centred the same way."""
    pair = measure(a, "tb-title", "tb-sidebar", out_dir, "pair")
    alone = measure(a, "tb2-title", "tb2-sidebar", out_dir, "alone")
    px = 1 / pair["scale"]
    check("toolbar.title-gap", "gap" in pair and abs(pair["gap"] - GAP) <= px + 0.01, {k: pair.get(k) for k in ("gap", "ink", "lines", "scale")})
    check("toolbar.title-pair-centred", "centre_off" in pair and abs(pair["centre_off"]) <= px + 0.01, {k: pair.get(k) for k in ("centre_off", "ink", "control")})
    check("toolbar.title-alone-centred", "centre_off" in alone and abs(alone["centre_off"]) <= px + 0.01 and len(alone["ink"]) == 1,
          {k: alone.get(k) for k in ("centre_off", "ink", "control")})
    return pair, alone


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--out") + 1] if "--out" in sys.argv else None
    if out:
        os.makedirs(out, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "desktop.mjs"), size="900x560")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        for tid, cid, name in (("tb-title", "tb-sidebar", "pair"), ("tb2-title", "tb2-sidebar", "alone")):
            if find(a.tree(), tid):
                print(json.dumps({name: measure(a, tid, cid, out, name)}))
    finally:
        a.stop()
