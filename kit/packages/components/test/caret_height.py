#!/usr/bin/env python3
"""The caret's height and place against the text, in every text field size and a text area,
compared with where AppKit draws its insertion point for the same font and size (measured in the
macOS test VM with tests/bench/appkit/caret.swift; kit/docs/caret.md, "Height").

For each field it clicks the field (the caret goes to the end of its text, "H "), takes a picture
of it through the inspect interface while the caret is solid, and reads from the picture:
  - the caret: the accent-coloured vertical bar inside the field; its height from its area (a
    2 pt bar with round ends of 1 pt radius loses (4 - pi) r^2 to its ends) and its centre from
    the area's centroid, so a soft end pixel counts for what it covers;
  - the baseline: the foot of the H's stems, and the cap height from their top, to sub-pixel
    precision the same way (each edge row counts for its share of a full stem row).
It prints the caret's top above and bottom below the baseline, in points, and fails a field
where either is more than half a point from AppKit's. An empty field must put its caret on the
same rows as a field of its size with text, and a text area's caret on a blank line on the same
rows as on a line with text (where no glyph gives the baseline). Linux, in the headless session
(tests/lib/session.sh), at the session's scale; run it at scale 1 and at scale 2.
  python3 caret_height.py"""
import os, sys, time, json

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, pointer, find  # noqa: E402
from behaviour import check, failures, key  # noqa: E402
import caret as C  # noqa: E402

# (text size, AppKit's caret top above and bottom below the baseline, in points). The text
# area is compared with an NSTextView at the font's own line height (AppKit's default; with an
# 18 pt paragraph line height AppKit's caret grows upwards to 15 above and 3 below).
FIELDS = {"f-small": (12, 12.0, 3.0), "f-regular": (13, 13.0, 3.0), "f-large": (14, 14.0, 3.0), "f-area": (13, 13.0, 3.0),
          "f-area2": (13, 13.0, 3.0)}
# Fields with no glyph beside the caret, and the field with text whose caret rows theirs must
# match, in its own picture (the fields are the same size).
SAME = {"f-empty": "f-regular", "f-blank": "f-area2"}
CAP = 0.727  # Inter's cap height, in em


def lum(p):
    return 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]


def measure(rows, scale):
    h, w = len(rows), len(rows[0])
    edge = int(4 * scale)
    bg = rows[h // 2][w - edge - 2]
    # The caret: its ink is the accent (red well above blue); text and the field are grey.
    warm = lambda p: max(0, (p[0] - p[2]) - (bg[0] - bg[2]))
    peak = max(warm(rows[y][x]) for y in range(edge, h - edge) for x in range(edge, w - edge)) or 1
    cov = lambda x, y: min(1.0, warm(rows[y][x]) / peak)
    best = {}
    for x in range(edge, w - edge):
        run = top = 0
        for y in range(h):
            if cov(x, y) > 0.5:
                run += 1
                if run > best.get(x, (0, 0))[0]:
                    best[x] = (run, y - run + 1)
            else:
                run = 0
    cols = [x for x, (run, _) in best.items() if run >= 8 * scale]
    if not cols:
        return None
    x0, x1 = min(cols) - 1, max(cols) + 1
    y_mid = best[cols[0]][1] + best[cols[0]][0] // 2
    ys = [y_mid]
    for step in (-1, 1):
        y = y_mid + step
        while 0 <= y < h and sum(cov(x, y) for x in range(x0, x1 + 1)) > 0.02:
            ys.append(y)
            y += step
    row = {y: sum(cov(x, y) for x in range(x0, x1 + 1)) for y in ys}
    area = sum(row.values())
    width = max(row.values())
    r = width / 2
    height = (area + (4 - 3.14159265) * r * r) / width
    centre_y = sum((y + 0.5) * v for y, v in row.items()) / area
    caret_top, caret_bot = centre_y - height / 2, centre_y + height / 2
    centre_x = sum((x + 0.5) * cov(x, y) for y in ys for x in range(x0, x1 + 1)) / area
    out = {"caret height": height / scale, "caret width": width / scale,
           "caret px": [round(caret_top, 2), round(caret_bot, 2)], "caret x px": round(centre_x, 2)}
    # The H: left of the caret, away from it by a point and a half.
    hx1 = x0 - int(1.5 * scale)
    if hx1 <= edge + 1:
        return out  # an empty field: no glyph before the caret
    lb = lum(bg)
    hcov = [[abs(lum(rows[y][x]) - lb) for x in range(edge, hx1)] for y in range(h)]
    hpeak = max(max(r_) for r_ in hcov) or 1
    ink = [sum(v / hpeak for v in r_) for r_ in hcov]
    inked = [y for y in range(h) if ink[y] > 0.03 * max(ink)]
    if not inked:
        return out
    # The H's run of rows (the label above the field is a separate run, if in the picture).
    runs, cur = [], []
    for y in inked:
        if cur and y != cur[-1] + 1:
            runs.append(cur)
            cur = []
        cur.append(y)
    runs.append(cur)
    hrun = min(runs, key=lambda rr: abs((rr[0] + rr[-1]) / 2 - centre_y))
    # A full row of the two stems: the median of the H's inner rows (the stems run most of its
    # height; the crossbar is a few rows of more ink, the edge rows less).
    inner = sorted(ink[y] for y in hrun[1:-1]) or [ink[hrun[0]]]
    full = inner[len(inner) // 2]
    base = hrun[-1] + min(1.0, ink[hrun[-1]] / full)
    capt = hrun[0] + 1 - min(1.0, ink[hrun[0]] / full)
    out.update({"caret top": (base - caret_top) / scale, "caret bottom": (caret_bot - base) / scale,
                "cap height": (base - capt) / scale, "baseline px": round(base, 2)})
    return out


# The selection highlight's top above and bottom below the baseline, in points, per field, as
# drawn before the caret hung from the baseline (the highlight is not the caret's: it spans the
# line box). Read with the centred caret (--caret-extent: 1.21em) on 2026-12-17, at scale 1; at
# scale 2 the regular field and the text areas read half a point lower (13.5, 4.5), as the
# baseline snaps.
SELECTION = {"f-small": (12.0, 4.0), "f-regular": (14.0, 4.0), "f-large": (15.0, 5.0), "f-area": (14.0, 4.0), "f-area2": (32.0, 4.0)}


def selection_rows(rows, scale, base_px):
    """The selection highlight's top above and bottom below the baseline (`base_px`), in points,
    in a picture of a field whose text is selected: the run of rows, holding the baseline, whose
    strongest warm tint is at least half the strongest of all. None if the picture has no selection."""
    h, w = len(rows), len(rows[0])
    edge = int(4 * scale)
    bg = rows[h // 2][w - edge - 2]
    # Each row's strongest tint: the selected space after the H is the highlight alone, where the
    # glyph's ink would lower a row's sum.
    warm = [max(max(0, (px[0] - px[2]) - (bg[0] - bg[2])) for px in r[edge:w - edge]) for r in rows]
    peak = max(warm) or 1
    ys = [y for y in range(h) if warm[y] > 0.5 * peak]
    if not ys:
        return None
    # The run of rows that holds the baseline: the focus ring's rows, above and below, are as warm.
    runs, cur = [], [ys[0]]
    for y in ys[1:]:
        if y != cur[-1] + 1:
            runs.append(cur)
            cur = []
        cur.append(y)
    runs.append(cur)
    run = min(runs, key=lambda r: 0 if r[0] <= base_px - 1 <= r[-1] else min(abs(r[0] - base_px), abs(r[-1] - base_px)))
    # Whole rows: the highlight's edges are on device pixels, and a row beside it may be the ring's.
    top, bot = run[0], run[-1] + 1
    return [round((base_px - top) / scale, 2), round((bot - base_px) / scale, 2)]


def selection_check(a, fid, tag, size, base_px, scale, shots):
    """Selects the field's text and checks the highlight's rows (`selection_rows`) against where
    they were before the caret hung from the baseline."""
    key("ctrl+a")
    time.sleep(0.25)
    p = os.path.join(shots, f"{tag}.selected.png")
    a.inspect.call("snapshot", path=p, id=fid)
    key("End")
    _, _, rows = C.read_png(p)
    got = selection_rows(rows, scale, base_px)
    if got is None:
        check(f"selection.{tag}", False, "no selection in the picture")
        return None
    want = SELECTION.get(fid)
    ok = want is None or (abs(got[0] - want[0]) <= 0.5 and abs(got[1] - want[1]) <= 0.5)
    check(f"selection.{tag}", ok, {"above, below the baseline": got, "before": want, "scale": round(scale, 3)})
    return got


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "caret.mjs"), size="420x640")
    shots = os.path.join(KIT, "tests", "results", "caret-height")
    os.makedirs(shots, exist_ok=True)
    measured = {}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        for dark in (False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.3)
            seen = measured["dark" if dark else "light"] = {}
            for fid in [*FIELDS, *SAME]:
                x, y = centre(a, fid)
                pointer("move", int(x), int(y))
                pointer("click")
                time.sleep(0.25)
                key("ctrl+End")
                tag = f"{fid}{'.dark' if dark else ''}"
                p = os.path.join(shots, f"{tag}.png")
                a.inspect.call("snapshot", path=p, id=fid)
                w, _, rows = C.read_png(p)
                scale = w / find(a.tree(), fid)["bounds"][2]
                m = measure(rows, scale)
                if m is None:
                    check(f"caret-height.{tag}", False, "no caret in the picture")
                    continue
                m = {k: (round(v, 2) if isinstance(v, float) else v) for k, v in m.items()}
                seen[fid] = m
                if fid in SAME:
                    ref = seen.get(SAME[fid])
                    ok = ref is not None and all(abs(p - q) <= 0.25 for p, q in zip(m["caret px"], ref["caret px"]))
                    check(f"caret-rows.{tag}", ok, {"caret px": m["caret px"], SAME[fid]: ref and ref["caret px"], "scale": round(scale, 3)})
                    continue
                size, top, bottom = FIELDS[fid]
                m.update(scale=round(scale, 3), size=size, appkit=[top, bottom], cap_expected=round(CAP * size, 2))
                ok = abs(m["caret top"] - top) <= 0.5 and abs(m["caret bottom"] - bottom) <= 0.5
                check(f"caret-height.{tag}", ok, m)
                # Only the caret's height and place change: its width is still the token's, and
                # the selection highlight still spans the line box, top and bottom where they
                # were before the caret hung from the baseline.
                width = C.tokens()["width"]
                check(f"caret-width.{tag}", abs(m["caret width"] - width) <= 0.35, {"drawn": m["caret width"], "token": width})
                if not dark:
                    m["selection"] = selection_check(a, fid, tag, size, m["baseline px"], scale, shots)
    finally:
        a.stop()
    # Every reading, to compare two builds (the caret's x and the selection must not move).
    with open(os.path.join(shots, "measured.json"), "w") as f:
        json.dump(measured, f, indent=1)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
