#!/usr/bin/env python3
"""The caret, a line's selection highlight and the line box, in every text field size and in text
areas: one height, at one place (T207; kit/docs/caret.md, "Height" and "Selection"). A text
field's line is the font's own (scale.ts `line`: 15, 16, 17 pt at 12, 13, 14 pt), and the
caret and each line's highlight are the line box, as AppKit draws both.

For each field it clicks the field (the caret goes to the end of its text, "H "), takes a picture
of it through the inspect interface while the caret is solid, and reads from the picture:
  - the caret: the accent-coloured vertical bar inside the field; its height from its area (a
    2 pt bar with round ends of 1 pt radius loses (4 - pi) r^2 to its ends) and its centre from
    the area's centroid, so a soft end pixel counts for what it covers;
  - the baseline: the foot of the H's stems, and the cap height from their top, to sub-pixel
    precision the same way (each edge row counts for its share of a full stem row).
It fails a field whose caret's top or bottom is more than a third of a device pixel from its line
box's (the lines are centred in the field), and reports the caret's top above and bottom below
the baseline beside AppKit's (until T207 it held those to AppKit's within half a point: the caret
was then hung from the baseline). An empty field must put its caret on the same rows as a field
of its size with text, and a text area's caret on a blank line on the same rows as on a line with
text.

The selection's highlight: selecting a field's text, the highlight's top and bottom must be the
caret's within a quarter point (half a device pixel more where the line box lies between two
rows), light and dark; over several lines (a paragraph that wraps, a blank line, a selection
ending at a line's start, a line of two boxes in mixed directions) the highlight must have no
unpainted row between lines, its top the first line's caret top and its bottom the last selected
line's caret bottom. In a text area of every control size (f-multi, f-multi-small,
f-multi-large) the caret on each line must stand on that line's box, to the device pixel, and a
selection of everything must be equal bands that touch: highlighted rows from the first line
box's top to the last line box's bottom, none unpainted and none painted twice (a row where two
lines' highlights overlap is darker). The pictures go to tests/results/caret-height, and beside
the CI logs.
And the caret's place along the line (T821): its middle is the insertion point, which is where a
selection made from there begins, at the start, inside and at the end of a line; and the whole of its
width is drawn, at both ends of a text longer than its field too.
Linux, in the headless session (tests/lib/session.sh), at the session's scale; run it at scale 1
and at scale 2. Between them a line's height is not a whole number of pixels: `--between` holds the
text areas' lines to where the renderer's rounding puts them (T909, `drawn_lines`).
  python3 caret_height.py
  python3 caret_height.py --between    # the text areas' lines at 1.25, 1.5 and 1.75, in a session of any scale"""
import math, os, re, subprocess, sys, time, json, shutil

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, pointer, find  # noqa: E402
from checks import check, failures  # noqa: E402
from behaviour import key  # noqa: E402
import caret as C  # noqa: E402

# (text size, AppKit's caret top above and bottom below the baseline, in points), reported beside
# ours. AppKit's text view at the font's own line height: its caret is the line fragment.
FIELDS = {"f-small": (12, 12.0, 3.0), "f-regular": (13, 13.0, 3.0), "f-large": (14, 14.0, 3.0), "f-area": (13, 13.0, 3.0),
          "f-area2": (13, 13.0, 3.0)}
# Fields with no glyph beside the caret, and the field with text whose caret rows theirs must
# match, in its own picture (the fields are the same size).
SAME = {"f-empty": "f-regular", "f-blank": "f-area2"}
CAP = 0.727  # Inter's cap height, in em
# Where each field's line boxes are: (control size, the lines it is tall, single-line, the line
# the caret is on when its text ends). Single-line fields are lowered where the scale says.
BOXES = {"f-small": ("small", 1, True, 0), "f-regular": ("regular", 1, True, 0), "f-large": ("large", 1, True, 0),
         "f-area": ("regular", 2, False, 0), "f-area2": ("regular", 2, False, 1)}
# The scales between 1 and 2 that `between` looks at.
BETWEEN = [1.25, 1.5, 1.75]

# The text areas of four lines at each control size, held to one height for caret, highlight and line.
# (control size, the lines it is tall: the paragraph wraps onto three lines at 14 pt).
AREAS = {"f-multi": ("regular", 4), "f-multi-small": ("small", 5), "f-multi-large": ("large", 5)}


def scale_table():
    """The control scale's sizes (src/scale.ts), as numbers: height, line, lower..."""
    src = open(os.path.join(HERE, "..", "src", "scale.ts")).read()
    out = {}
    for name, body in re.findall(r"\b(small|regular|large): \{([^}]*)\}", src):
        out[name] = {k: float(v) for k, v in re.findall(r"(\w+): (-?[\d.]+)", body)}
    return out


SIZES = scale_table()


def line_boxes(size, lines, single, h_px, scale):
    """The field's line boxes, top and bottom in device pixels of its picture (`h_px` tall): the
    lines are centred in the field (the padding is the same above and below), a single-line field
    placed as scale.ts `fieldInset` places it (moved by the size's `lower`)."""
    m = SIZES[size]
    line = m["line"]
    top = (h_px / scale - lines * line) / 2 + (m.get("lower", 0) if single else 0)
    return [[round((top + i * line) * scale, 2), round((top + (i + 1) * line) * scale, 2)] for i in range(lines)]


def whole(scale):
    """Whether a point is a whole number of device pixels."""
    return abs(scale - round(scale)) < 0.01


# Inter's ascent and descent, in em (its hhea table: 1984 and 494 of 2048).
ASCENT, DESCENT = 0.96875, 0.2412109375
# The areas' text: its paragraphs, as (the lines it wraps onto, whether it is blank).
PARAGRAPHS = [(2, False), (1, True), (1, False)]


def drawn_lines(size, tall, bounds, scale):
    """Where each line of an area's text is drawn, top and bottom in device pixels of its picture,
    where a point is not a whole number of pixels (T909). The renderer rounds as it lays text out: the
    font's ascent and descent, each line's top in its paragraph and each paragraph's top are whole
    pixels; a line's box takes in its letters' where they reach past it; a blank line is as tall as
    the line height, not rounded. The area starts on a whole pixel, its padding does not."""
    half_up = lambda v: math.floor(v + 0.5)
    line = SIZES[size]["line"]
    height, pad = line * scale, (bounds[3] - tall * line) / 2
    up, down = half_up(ASCENT * SIZES[size]["text"] * scale), half_up(DESCENT * SIZES[size]["text"] * scale)
    over = up + math.floor((height - up - down) / 2)
    y = bounds[1] * scale
    start = half_up(y) - math.floor(y + 1e-3) + pad * scale
    out, before = [], 0
    for lines, blank in PARAGRAPHS:
        at = start + half_up(before * height)
        for i in range(lines):
            top = half_up(i * height)
            base = top + over
            ends = (0, height) if blank else (min(top, base - up), max(half_up(base + height - over), base + down))
            out.append([round(at + ends[0], 2), round(at + ends[1], 2)])
        before += lines
    return out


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


def selection_check(a, fid, tag, base_px, caret_px, scale, shots):
    """Selects the field's text and checks the highlight's rows (`selection_rows`): the caret's
    (`caret_px`, its top and bottom rows) within a quarter point."""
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
    caret = [round((base_px - caret_px[0]) / scale, 2), round((caret_px[1] - base_px) / scale, 2)]
    # f-area2's selection runs over two lines (its caret is on the second): its bottom is the
    # caret's, its top the first line's (multi_check judges tops over several lines).
    # The highlight's edges are whole rows; the caret's may lie between two where the line box
    # does (a 17 pt line centred in a 28 pt field at scale 1): half a device pixel more then.
    tol = max(0.25, 0.55 / scale)
    ok = (fid == "f-area2" or abs(got[0] - caret[0]) <= tol) and abs(got[1] - caret[1]) <= tol
    check(f"selection.{tag}", ok, {"above, below the baseline": got, "caret": caret, "scale": round(scale, 3)})
    return got


def warm_rows(rows, scale):
    """Each row's strongest warm tint inside the field (`selection_rows`'s measure), and the
    level above which a row is highlighted."""
    h, w = len(rows), len(rows[0])
    edge = int(4 * scale)
    bg = rows[h // 2][w - edge - 2]
    warm = [max(max(0, (px[0] - px[2]) - (bg[0] - bg[2])) for px in r[edge:w - edge]) for r in rows]
    return warm, 0.5 * (max(warm) or 1)


def caret_rows(a, fid, keys, scale):
    """The caret's top and bottom rows, in device pixels, after `keys`."""
    # The keys in one call, 30 ms apart, in order (T359): a call a key, each followed by 0.25 s, took
    # most of this check's time.
    key(*keys)
    time.sleep(0.25)
    p = os.path.join(KIT, "tests", "results", "caret-height", f"{fid}.caret.png")
    a.inspect.call("snapshot", path=p, id=fid)
    _, _, rows = C.read_png(p)
    m = measure(rows, scale)
    return m and m["caret px"]


# Selections over several lines in the text area f-multi ("H the first line wraps onto a
# second", a blank line, "H last"): the keys that make the selection, and the keys that put the
# caret on its first line and on its last selected line, whose caret's top and bottom the
# highlight's must be.
MULTI = {
    "all": (["ctrl+a"], ["ctrl+Home"], ["ctrl+End"]),
    # Ending at the last line's start: the blank line's line break is the last selected.
    "to-line-start": (["ctrl+End", "Home", "shift+ctrl+Home"], ["ctrl+Home"], ["ctrl+End", "Up", "Home"]),
    # From the blank line to the end.
    "from-blank": (["ctrl+End", "Up", "Home", "shift+ctrl+End"], ["ctrl+End", "Up", "Home"], ["ctrl+End"]),
}


# A first line that mixes directions ("H ab", Hebrew, "cd ..."), so the line holds several
# boxes, wrapping onto a second.
# From the second Hebrew letter to the end: the first line's selection is two boxes, the Hebrew
# letters left of the unselected first one, and what follows it on the right.
SIX = ["ctrl+Home"] + ["Right"] * 6
BIDI = {"all": (["ctrl+a"], ["ctrl+Home"], ["ctrl+End"]),
        "from-hebrew": ([*SIX, "shift+ctrl+End"], SIX, ["ctrl+End"])}


def multi_check(a, tag, scale, shots, fid="f-multi", cases=MULTI):
    """Selections over several lines: one run of highlighted rows from the first line's caret top
    to the last line's caret bottom, no unpainted row between lines."""
    x, y = centre(a, fid)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.25)
    out = {}
    for name, (select, first, last) in cases.items():
        top = caret_rows(a, fid, first, scale)
        bottom = caret_rows(a, fid, last, scale)
        key(*select)
        time.sleep(0.25)
        p = os.path.join(shots, f"{fid}.{name}{'.dark' if '.dark' in tag else ''}.png")
        a.inspect.call("snapshot", path=p, id=fid)
        key("ctrl+End")
        _, _, rows = C.read_png(p)
        if not top or not bottom:
            check(f"selection-lines.{fid}.{name}{tag}", False, "no caret in the picture")
            continue
        warm, level = warm_rows(rows, scale)
        lit = [yy for yy in range(len(rows)) if warm[yy] > level]
        # The highlighted rows between the expected top and bottom, and any row not highlighted.
        t, b = round(top[0]), round(bottom[1])
        gaps = [yy for yy in range(t, b) if warm[yy] <= level]
        inside = [yy for yy in lit if t - 3 * scale <= yy < b + 3 * scale]
        got = [inside[0], inside[-1] + 1] if inside else None
        # The highlighted runs across a row in the first line: two for a line of two boxes.
        h, w = len(rows), len(rows[0])
        edge = int(4 * scale)
        bg = rows[h // 2][w - edge - 2]
        ry = min(h - 1, int(top[0] + 2 * scale))
        lit_x = [max(0, (px[0] - px[2]) - (bg[0] - bg[2])) > level for px in rows[ry][edge:w - edge]]
        # Glyph strokes cross the row: a gap narrower than 3 pt is a glyph, not between boxes.
        xs = [i for i, v in enumerate(lit_x) if v]
        boxes = (1 + sum(1 for p_, q_ in zip(xs, xs[1:]) if q_ - p_ > 3 * scale)) if xs else 0
        seen = {"rows": got, "caret top, bottom": [round(top[0], 2), round(bottom[1], 2)], "unpainted rows": gaps[:12],
                "boxes on the first line": boxes, "scale": round(scale, 3)}
        out[name] = seen
        ok = got is not None and not gaps and abs(got[0] - top[0]) / scale <= 0.25 and abs(got[1] - bottom[1]) / scale <= 0.25
        # The mixed-direction case must hold two boxes on its first line, or it proves nothing.
        ok = ok and (name != "from-hebrew" or boxes >= 2)
        check(f"selection-lines.{fid}.{name}{tag}", ok, seen)
    return out


# Where the caret is put, by keys; the key that selects one character from there; and which edge of
# that selection is the insertion point.
PLACES = {"start": (["Home"], "shift+Right", 0), "inside": (["Home", "Right"], "shift+Right", 0), "end": (["End"], "shift+Left", 1)}


def highlight_edges(rows, scale, caret_top):
    """The selection highlight's left and right edges, in device pixels, read on a row just under
    the top of its line, above the glyphs. None if the row has none."""
    y, edge = int(round(caret_top)) + 1, int(4 * scale)
    bg = rows[y][len(rows[0]) - edge - 2]
    warm = {x: max(0, (rows[y][x][0] - rows[y][x][2]) - (bg[0] - bg[2])) for x in range(edge, len(rows[0]) - edge)}
    peak = max(warm.values())
    lit = [x for x, v in warm.items() if v > 0.5 * peak]
    return (lit[0], lit[-1] + 1) if peak > 4 else None


def place_check(a, fid, tag, scale, shots):
    """The caret's middle against the insertion point, and its whole width (T821). A bar of an odd
    number of device pixels cannot be centred on a pixel's edge: half a device pixel is allowed."""
    x, y = centre(a, fid)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.25)
    for where, (keys, select, side) in PLACES.items():
        pictures = []
        for name, press in (("caret", keys), ("selected", [select])):
            key(*press)
            time.sleep(0.25)
            p = os.path.join(shots, f"{fid}.{where}.{name}{tag}.png")
            a.inspect.call("snapshot", path=p, id=fid)
            pictures.append(C.read_png(p)[2])
        m = measure(pictures[0], scale)
        edges = m and highlight_edges(pictures[1], scale, m["caret px"][0])
        if not edges:
            check(f"caret-place.{fid}.{where}{tag}", False, {"caret": m, "selection": edges})
            continue
        off = m["caret x px"] - edges[side]
        check(f"caret-place.{fid}.{where}{tag}", abs(off) <= 0.6 and abs(m["caret width"] - C.tokens()["width"]) <= 0.35,
              {"caret's middle less the insertion point, pt": round(off / scale, 2), "width, pt": round(m["caret width"], 2), "scale": round(scale, 3)})


def png_width(a, fid, shots):
    """The width of a picture of `fid`, in device pixels: that the display's scale is the one asked for."""
    p = os.path.join(shots, f"{fid}.width.png")
    a.inspect.call("snapshot", path=p, id=fid)
    return C.read_png(p)[0]


def lines_check(a, fid, size, tall, tag, scale, shots, unit=1):
    """A text area `tall` lines tall (a paragraph that wraps, a blank line, a last line) at `size`:
    the caret on each line against that line's box, and a selection of everything against the
    boxes: one run of highlighted rows from the first box's top to the last's bottom, no row
    unpainted and none painted twice. `unit` is one point of the display in the test pointer's units."""
    x, y = centre(a, fid)
    pointer("move", int(x * unit), int(y * unit))
    pointer("click")
    time.sleep(0.25)
    carets = [caret_rows(a, fid, ["ctrl+Home"], scale)]
    for _ in range(5):
        c = caret_rows(a, fid, ["Down"], scale)
        if not c or not carets[-1] or abs(c[0] - carets[-1][0]) < 0.5:
            break
        carets.append(c)
    p = os.path.join(KIT, "tests", "results", "caret-height", f"{fid}.caret.png")
    _, h_px, _ = C.read_png(p)
    boxes = line_boxes(size, tall, False, h_px, scale) if whole(scale) else drawn_lines(size, tall, find(a.tree(), fid)["bounds"], scale)
    out = {"line": SIZES[size]["line"], "scale": round(scale, 3), "lines": []}
    ok = all(carets) and len(carets) >= 3
    for i, c in enumerate(carets):
        if not c or i >= len(boxes):
            continue
        d = [round(c[0] - boxes[i][0], 2), round(c[1] - boxes[i][1], 2)]
        out["lines"].append({"caret px": c, "line box px": boxes[i], "caret less box px": d})
        # To the device pixel: the caret's ends are whole pixels; the reading is its centroid.
        ok = ok and all(abs(v) <= 0.3 for v in d)
    check(f"line-caret.{fid}{tag}", ok, out)
    # Everything selected: equal bands that touch.
    key("ctrl+a")
    time.sleep(0.25)
    p = os.path.join(shots, f"{fid}.all{tag}.png")
    a.inspect.call("snapshot", path=p, id=fid)
    key("ctrl+End")
    _, _, rows = C.read_png(p)
    warm, level = warm_rows(rows, scale)
    n = len(carets)
    t, b = (math.floor(v + 0.5) for v in (boxes[0][0], boxes[n - 1][1]))
    lit = [yy for yy in range(len(rows)) if warm[yy] > level]
    inside = [yy for yy in lit if t - 3 * scale <= yy < b + 3 * scale]
    got = [inside[0], inside[-1] + 1] if inside else None
    gaps = [yy for yy in range(t, b) if warm[yy] <= level]
    # A row painted twice is warmer than the band's other rows (the highlight is translucent).
    band = sorted(warm[yy] for yy in range(t, b))
    med = band[len(band) // 2] if band else 0
    twice = [yy for yy in range(t, b) if warm[yy] > 1.12 * med]
    seen = {"rows": got, "line boxes": [t, b], "unpainted rows": gaps[:12], "rows painted twice": twice[:12],
            "lines": n, "scale": round(scale, 3)}
    ok = got is not None and got == [t, b] and not gaps and not twice
    check(f"line-bands.{fid}{tag}", ok, seen)
    out["bands"] = seen
    return out


def between():
    """The text areas' lines at the scales between 1 and 2 that we ship (T909): the session's display is
    set to each, and back. A selection's rows, and the caret's on each line, in light."""
    shots = os.path.join(KIT, "tests", "results", "caret-height")
    os.makedirs(shots, exist_ok=True)
    sway = lambda *args: subprocess.run(["swaymsg", *args], check=True, capture_output=True, text=True, timeout=10).stdout
    display = json.loads(sway("-t", "get_outputs", "-r"))[0]
    try:
        for scale in BETWEEN:
            sway("output", display["name"], "scale", str(scale))
            a = App(bundle=os.path.join(HERE, "app", "dist", "caret.mjs"), size="620x640")
            try:
                a.wait_first_frame()
                a.wait_sockets()
                a.inspect.idle(5)
                time.sleep(0.3)
                for fid, (size, tall) in AREAS.items():
                    # The test pointer keeps the points of the scale the session was started at.
                    seen = lines_check(a, fid, size, tall, f"@{scale}", scale, shots, unit=scale / display["scale"])
                    check(f"line-scale.{fid}@{scale}", abs(png_width(a, fid, shots) - find(a.tree(), fid)["bounds"][2] * scale) <= 1, {"lines": len(seen["lines"])})
            finally:
                a.stop()
    finally:
        sway("output", display["name"], "scale", str(display["scale"]))
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "caret.mjs"), size="620x640")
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
                # The caret's line box (reported; held to the caret in the text areas, whose lines
                # start on whole points; a single-line field's may lie on a half point).
                bs, nl, single, at = BOXES[fid]
                box = line_boxes(bs, nl, single, len(rows), scale)[at]
                m["line box px"] = box
                # The caret is the line box (T207): its top and bottom the box's, within a
                # third of a device pixel (the reading is the bar's centroid). Where it lands
                # against the baseline is reported beside AppKit's (13 above and 3 below at 13 pt,
                # in a line of the font's own height), not judged.
                d = [round(m["caret px"][0] - box[0], 2), round(m["caret px"][1] - box[1], 2)]
                m["caret less line box px"] = d
                check(f"caret-height.{tag}", all(abs(v) <= 0.3 for v in d), m)
                # The caret's width is still the token's, and the selection is as tall as the caret.
                width = C.tokens()["width"]
                check(f"caret-width.{tag}", abs(m["caret width"] - width) <= 0.35, {"drawn": m["caret width"], "token": width})
                m["selection"] = selection_check(a, fid, tag, m["baseline px"], m["caret px"], scale, shots)
            for fid in ("f-small", "f-regular", "f-large", "f-long", "f-area2"):
                place_check(a, fid, ".dark" if dark else "", scale, shots)
            seen["f-multi"] = multi_check(a, ".dark" if dark else "", scale, shots)
            seen["f-bidi"] = multi_check(a, ".dark" if dark else "", scale, shots, "f-bidi", BIDI)
            for fid, (size, tall) in AREAS.items():
                seen[f"{fid} lines"] = lines_check(a, fid, size, tall, ".dark" if dark else "", scale, shots)
            for fid in ("f-multi-small", "f-multi-large"):
                seen[fid] = multi_check(a, ".dark" if dark else "", scale, shots, fid)
    finally:
        a.stop()
    # Every reading, to compare two builds (the caret's x and the selection must not move).
    with open(os.path.join(shots, "measured.json"), "w") as f:
        json.dump(measured, f, indent=1)
    # The selection's pictures beside the CI logs, to be looked at (magnified) without a run.
    logs = os.path.join(KIT, "..", "build", "ci-logs")
    if os.path.isdir(logs):
        keep = os.path.join(logs, "caret-selection")
        os.makedirs(keep, exist_ok=True)
        for f in os.listdir(shots):
            if ".selected" in f or f.startswith(("f-multi", "f-bidi.")) and ".caret" not in f:
                shutil.copy(os.path.join(shots, f), keep)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    between() if "--between" in sys.argv[1:] else main()
