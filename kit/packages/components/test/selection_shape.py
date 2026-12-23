#!/usr/bin/env python3
"""A text area's selection over several lines is one shape, with square corners (T207;
kit/docs/caret.md, "Selection"). The owner: "Round only at first and last line. Extend hightlights
to end of line.", then, 2026-12-22: "Let's not round text selection." So:
  - every line the selection runs past the end of is highlighted to the text's edge on the side
    the line ends (the right for a left-to-right paragraph, the left for a right-to-left one), and
    every line after the first from the edge it starts on: a line in the middle, blank or not,
    spans the text's whole width; the first line starts at the selection's start; the last stops
    at its last selected character;
  - every corner is square: the shape's outer corners (the first line's top ones, the last
    line's bottom ones), the joins between lines, with no notch, no gap and no row painted twice
    (the highlight is translucent: a doubled row would be darker), and the four corners of a
    selection within one line or of each of two shapes that do not meet. A corner pixel is the
    highlight's colour (over 90% of it), as every pixel along the shape's edges is.

The test app (app/selection.tsx) has text areas of three lines at the regular size, 240 pt wide,
one per case. For each case it puts the caret where the selection will start and where it will
end and reads the caret's place from a picture (caret_height.measure), makes the selection with
the keyboard, takes a picture of the field through the inspect interface, and reads from it, on
each line (caret_height.line_boxes), the highlight's left and right ends on a row 2 pt below the
line's top and one 2 pt above its bottom (rows the text's glyphs do not reach: the texts have no
descenders), the corner pixels' share of the highlight, and the colour of every
pixel across each join. The text's edges are the symmetric content box: the highlight of a whole
line must span from where the caret stands at a line's start to as far from the right edge.

Cases: s-three (from the middle of the first line to the middle of the third), s-blank (the same
over a blank line), s-single (within one line: four square corners, ends at the characters;
its picture's digest is printed, to compare two builds byte for byte), s-rtl (right-to-left
paragraphs: the first line runs to the left edge), s-wrap (one paragraph that wraps onto three
rows: the rows behave as lines), s-trail (Select All in "H one line\\nH two\\n": the second line's
line break is selected, so it runs to the edge and is the shape's last line, square at the
bottom; the empty line after the last break holds no character and shows nothing), s-line (one
whole line with its line break: to the edge, four square corners, nothing on the next line),
s-apart (two lines whose parts do not meet: the first from its start to the edge, the second from
the edge to its end, left of where the first starts; two shapes, each with four square corners).
Light and dark; Linux, in the headless session (tests/lib/session.sh), at the session's scale:
run it at scale 1 and 2. The pictures go to tests/results/selection-shape, and beside the CI logs.
  python3 selection_shape.py"""
import hashlib, os, sys, time, json, shutil

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, pointer, find  # noqa: E402
from behaviour import check, failures, key  # noqa: E402
import caret as C  # noqa: E402
import caret_height as H  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "selection-shape")
LINES = 3  # every area is three lines tall
ROW_IN = 2.0  # how far in from a line's top and bottom its ends are read, in points
SQUARE = 0.9  # a square corner's pixel shows more of the highlight than this

# Each case: the keys that put the caret at the selection's start, at its end, and that make the
# selection (from a caret anywhere in the field).
START3 = ["ctrl+Home", *["Right"] * 8]
END3 = ["ctrl+End", *["Left"] * 4]
CASES = {
    "s-three": (START3, END3, [*START3, "shift+ctrl+End", *["shift+Left"] * 4]),
    "s-blank": (START3, END3, [*START3, "shift+ctrl+End", *["shift+Left"] * 4]),
    "s-single": (["ctrl+Home", "Right", "Right"], ["ctrl+Home", *["Right"] * 5], ["ctrl+Home", "Right", "Right", *["shift+Right"] * 3]),
    # Right to left: the arrows move the caret visually, so Left goes on into the text.
    "s-rtl": (["ctrl+Home", *["Left"] * 5], ["ctrl+End", *["Right"] * 3], ["ctrl+Home", *["Left"] * 5, "shift+ctrl+End", *["shift+Right"] * 3]),
    "s-wrap": (START3, END3, [*START3, "shift+ctrl+End", *["shift+Left"] * 4]),
    "s-trail": (["ctrl+Home"], ["ctrl+End"], ["ctrl+a"]),
    # The first line with its line break: from its start to the second line's start.
    "s-line": (["ctrl+Home"], ["ctrl+Home", "Down", "Home"], ["ctrl+Home", "shift+Down"]),
    # From before "here" at the end of the first line to the end of the short second line.
    "s-apart": (["ctrl+Home", *["Right"] * 28], ["ctrl+End"], ["ctrl+Home", *["Right"] * 28, "shift+ctrl+End"]),
}


def dist(p, q):
    return max(abs(p[i] - q[i]) for i in range(3))


def share(p, hl, bg):
    """How much of the highlight `hl` a pixel `p` over the background `bg` shows (0 to 1)."""
    d = [hl[i] - bg[i] for i in range(3)]
    n = sum(v * v for v in d) or 1
    return max(0.0, min(1.0, sum((p[i] - bg[i]) * d[i] for i in range(3)) / n))


def caret_x(a, fid, keys, scale, tag):
    # The keys in one call, 30 ms apart, in order (T359): a call a key, each followed by 0.25 s, took
    # most of this check's time.
    key(*keys)
    time.sleep(0.25)
    p = os.path.join(SHOTS, f"{tag}.caret.png")
    a.inspect.call("snapshot", path=p, id=fid)
    _, _, rows = C.read_png(p)
    m = H.measure(rows, scale)
    return (m and m["caret x px"]), rows


def extent(row, hl, lo, hi):
    """The first and one past the last pixel of `row[lo:hi]` that is the highlight; None if none."""
    xs = [x for x in range(lo, hi) if dist(row[x], hl) <= 8]
    return [xs[0], xs[-1] + 1] if xs else None


def case(a, fid, tag, scale, ref):
    """One case: the readings, and whether each property holds."""
    start, end, select = CASES[fid]
    x, y = centre(a, fid)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.25)
    xs, rest = caret_x(a, fid, start, scale, f"{tag}.start")
    xe, _ = caret_x(a, fid, end, scale, f"{tag}.end")
    home, _ = caret_x(a, fid, ["ctrl+Home", "Home"], scale, f"{tag}.home")
    # Where the caret stands: it is drawn from there, a caret's width (2 pt) to the right, and
    # read at its centre.
    xs, xe, home = [None if v is None else v - 1.0 * scale for v in (xs, xe, home)]
    key(*select)
    time.sleep(0.25)
    p = os.path.join(SHOTS, f"{tag}.png")
    a.inspect.call("snapshot", path=p, id=fid)
    key("ctrl+End")
    w, h, rows = C.read_png(p)
    s = scale
    edge = int(4 * s)
    boxes = [[round(t), round(b)] for t, b in H.line_boxes("regular", LINES, False, h, s)]
    r2 = int(round(ROW_IN * s))
    # Clean rows of each line, a little inside its top and bottom (where a rounded corner would
    # draw less), which the glyphs do not reach.
    tops = [t + r2 for t, _ in boxes]
    bots = [b - r2 - 1 for _, b in boxes]
    # The field's background, from the picture without a selection, and the highlight: the most
    # common colour on the first line's clean top row that is not the background.
    bg = rest[tops[0]][w - edge - 2][:3]
    counts = {}
    for yy in (tops[0], bots[0]):
        for px in rows[yy][edge:w - edge]:
            if dist(px, bg) > 10:
                counts[px[:3]] = counts.get(px[:3], 0) + 1
    if not counts:
        check(f"selection-shape.{tag}", False, "no highlight in the picture")
        return None
    hl = max(counts, key=counts.get)
    lines = []
    for i in range(LINES):
        top, bot = extent(rows[tops[i]], hl, edge, w - edge), extent(rows[bots[i]], hl, edge, w - edge)
        lines.append({"rows": boxes[i], "top row": top, "bottom row": bot})
    seen = {"sha1": hashlib.sha1(open(p, "rb").read()).hexdigest()[:16], "scale": round(s, 3), "caret start, end, line start px": [xs, xe, home], "lines": lines,
            "highlight": list(hl), "background": list(bg)}
    # The text's edges: a line starts where the caret stands at a line's start, and ends as far
    # from the field's right edge (the content box is centred in the field).
    left = ref.get("left")
    if left is None and home is not None and fid != "s-rtl":
        left = ref["left"] = round(home)
    if left is None:
        check(f"selection-shape.{tag}", False, {"no caret at a line's start": seen})
        return seen
    right = w - left
    seen["text edges px"] = [left, right]
    tol = 1.0 * s + 0.5  # a device pixel, and the half pixel a caret's centre is read to

    def near(v, want, t=tol):
        return v is not None and want is not None and abs(v - want) <= t

    def span(i):
        return lines[i]["top row"]

    def corner(xx, yy):
        return round(share(rows[yy][xx], hl, bg), 2)

    props = {}
    n = sum(1 for ln in lines if ln["top row"])
    if fid == "s-single":
        sp = span(0)
        props["one line, ends at its characters"] = sp is not None and near(sp[0], xs) and near(sp[1], xe) and n == 1
        if sp:
            t, b = boxes[0]
            cs = [corner(sp[0], t), corner(sp[1] - 1, t), corner(sp[1] - 1, b - 1), corner(sp[0], b - 1)]
            seen["corners"] = cs
            props["four square corners"] = all(c > SQUARE for c in cs)
    elif fid == "s-line":
        s0 = span(0)
        props["the line edge to edge"] = s0 is not None and near(s0[0], left) and near(s0[1], right)
        props["nothing on the next lines"] = n == 1 and lines[1]["bottom row"] is None and lines[2]["bottom row"] is None
        if s0:
            t, b = boxes[0]
            cs = [corner(left, t), corner(right - 1, t), corner(right - 1, b - 1), corner(left, b - 1)]
            seen["corners"] = cs
            props["four square corners"] = all(c > SQUARE for c in cs)
    elif fid == "s-apart":
        s0, s1 = span(0), span(1)
        props["first line from its start to the edge"] = s0 is not None and near(s0[0], xs) and near(s0[1], right)
        props["second line from the edge to its end"] = s1 is not None and near(s1[0], left) and near(s1[1], xe)
        props["the parts do not meet"] = s0 is not None and s1 is not None and s1[1] < s0[0]
        props["nothing on the third line"] = n == 2 and lines[2]["bottom row"] is None
        if s0 and s1:
            (t0, b0), (t1, b1) = boxes[0], boxes[1]
            cs = {"first line": [corner(s0[0], t0), corner(s0[1] - 1, t0), corner(s0[1] - 1, b0 - 1), corner(s0[0], b0 - 1)],
                  "second line": [corner(s1[0], t1), corner(s1[1] - 1, t1), corner(s1[1] - 1, b1 - 1), corner(s1[0], b1 - 1)]}
            seen["corners"] = cs
            props["two shapes, four square corners each"] = all(c > SQUARE for v in cs.values() for c in v)
    elif fid == "s-trail":
        s0, s1 = span(0), span(1)
        props["first line edge to edge"] = s0 is not None and near(s0[0], left) and near(s0[1], right)
        props["second line, its break selected, to the edge"] = s1 is not None and near(s1[0], left) and near(s1[1], right)
        props["the empty last line shows nothing"] = span(2) is None and lines[2]["bottom row"] is None
        if s0 and s1:
            t0, b1 = boxes[0][0], boxes[1][1]
            cs = {"first line top": [corner(left, t0), corner(right - 1, t0)], "second line bottom": [corner(left, b1 - 1), corner(right - 1, b1 - 1)]}
            seen["corners"] = cs
            props["square at the top of the first line and the bottom of the second"] = all(c > SQUARE for v in cs.values() for c in v)
            props["square join"] = all(corner(xx, yy) > SQUARE for xx in (left, right - 1) for yy in (boxes[0][1] - 1, boxes[1][0]))
            props["one colour across the join"] = seam(rows, hl, boxes, 0, [left, right], [left, right], r2, s, seen)
    else:
        rtl = fid == "s-rtl"
        s0, s1, s2 = span(0), span(1), span(2)
        ok_mid = xs is not None and xe is not None and (left + 10 * s < xs < right - 10 * s) and (left + 10 * s < xe < right - 10 * s)
        props["the selection starts and ends inside a line"] = ok_mid
        if rtl:
            props["first line from its start to the left edge"] = s0 is not None and near(s0[0], left) and near(s0[1], xs)
            props["last line from the right edge to its last character"] = s2 is not None and near(s2[1], right) and near(s2[0], xe)
        else:
            props["first line from its start to the right edge"] = s0 is not None and near(s0[0], xs) and near(s0[1], right)
            props["last line from the left edge to its last character"] = s2 is not None and near(s2[0], left) and near(s2[1], xe)
        props["middle line edge to edge"] = s1 is not None and near(s1[0], left) and near(s1[1], right)
        # The bottom rows agree with the top rows: one box a line.
        props["each line one box"] = all(ln["top row"] == ln["bottom row"] for ln in lines)
        if s0 and s1 and s2:
            (t0, b0), (t1, b1), (t2, b2) = boxes
            outer = {"first line top": [corner(s0[0], t0), corner(s0[1] - 1, t0)], "last line bottom": [corner(s2[0], b2 - 1), corner(s2[1] - 1, b2 - 1)]}
            joins = {"first line bottom": [corner(s0[0], b0 - 1), corner(s0[1] - 1, b0 - 1)],
                     "middle line": [corner(s1[0], t1), corner(s1[1] - 1, t1), corner(s1[0], b1 - 1), corner(s1[1] - 1, b1 - 1)],
                     "last line top": [corner(s2[0], t2), corner(s2[1] - 1, t2)]}
            seen["corners"] = {"outer": outer, "joins": joins}
            props["square at the outer ends"] = all(c > SQUARE for v in outer.values() for c in v)
            props["square joins"] = all(c > SQUARE for v in joins.values() for c in v)
            props["one colour across the joins"] = seam(rows, hl, boxes, 0, s0, s1, r2, s, seen) and seam(rows, hl, boxes, 1, s1, s2, r2, s, seen)
    seen["holds"] = props
    check(f"selection-shape.{tag}", all(props.values()), {"failed": [k for k, v in props.items() if not v], **seen})
    if not all(props.values()):
        print(f"  {tag}: " + json.dumps({k: seen.get(k) for k in ("lines", "text edges px", "corners", "seams")})[:1500], flush=True)
    return seen


def seam(rows, hl, boxes, i, a, b, r2, s, seen):
    """Across the join of line `i` (spanning `a`) and line `i + 1` (spanning `b`): every pixel of
    the two rows each side of it, where both lines are highlighted (away from their ends), is the
    highlight's colour (no gap, no doubled row)."""
    y = boxes[i][1]
    lo, hi = max(a[0], b[0]) + r2 + 1, min(a[1], b[1]) - r2 - 1
    off = []
    for yy in range(y - 2, y + 2):
        for xx in range(lo, hi):
            if dist(rows[yy][xx], hl) > 3:
                off.append([xx, yy, list(rows[yy][xx][:3])])
    seen.setdefault("seams", []).append({"join": [i, i + 1], "columns": [lo, hi], "off colour": off[:6], "count": len(off)})
    return hi > lo and not off


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "selection.mjs"), size="640x460")
    os.makedirs(SHOTS, exist_ok=True)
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
            ref = {}
            for fid in CASES:
                tag = f"{fid}{'.dark' if dark else ''}"
                w = C.read_png(snap(a, fid))[0]
                scale = w / find(a.tree(), fid)["bounds"][2]
                seen[fid] = case(a, fid, tag, scale, ref)
    finally:
        a.stop()
    with open(os.path.join(SHOTS, "measured.json"), "w") as f:
        json.dump(measured, f, indent=1)
    logs = os.path.join(KIT, "..", "build", "ci-logs")
    if os.path.isdir(logs):
        keep = os.path.join(logs, "selection-shape")
        os.makedirs(keep, exist_ok=True)
        for f in os.listdir(SHOTS):
            if f.endswith(".png") and ".caret" not in f:
                shutil.copy(os.path.join(SHOTS, f), keep)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


def snap(a, fid):
    p = os.path.join(SHOTS, f"{fid}.rest.png")
    a.inspect.call("snapshot", path=p, id=fid)
    return p


if __name__ == "__main__":
    main()
