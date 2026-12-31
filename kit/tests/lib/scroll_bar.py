"""The overlay scroll bar, read from pictures (kit/docs/scrolling.md, "The overlay scroll bar"):
the canvas's "Scroll bar" entry, driven with compositor input, its lists' right edges pictured
through our inspect interface and the knob found in the pixels. Each check compares what is
drawn with the --scroll-bar-* tokens of kit/design/theme.css, allowing for the time a picture
takes, so a loaded machine makes a check looser, never wrong.

Used by tests/conformance/run.py (`--only scroll-bar`)."""
import math, os, re, signal, subprocess, time

from driving import chord, typed, wait_for
from kitapp import NODE, line_call, pointer, run_folder, window_rect

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
ROW = 28  # the entry's row height (h-7)
CONTENT = "bar-long-content"  # the entry's element around the long list's rows
LEFT = 6  # reference columns pictured left of the strip
STRIP = 14


def tokens():
    """The --scroll-bar-* tokens, as numbers (points and seconds); colours are left as text."""
    css = open(os.path.join(KIT, "design", "theme.css")).read()
    out = {}
    for name, v in re.findall(r"--scroll-bar-([a-z-]+):\s*([^;]+);", css):
        v = v.strip()
        if v.endswith("ms"):
            out[name] = float(v[:-2]) / 1000
        elif v.endswith("px"):
            out[name] = float(v[:-2])
        else:
            out[name] = v
    return out


def read_png(path):
    from PIL import Image
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = list(im.getdata())
    return w, h, [px[y * w:(y + 1) * w] for y in range(h)]


def nodes(n, acc):
    for c in n if isinstance(n, list) else [n]:
        acc.append(c)
        nodes(c.get("children") or [], acc)
    return acc


class Canvas:
    """The canvas in dev mode on kit/, as the owner starts it, with an inspect socket."""

    def __init__(self, run, dark=False):
        self.run = run
        os.makedirs(run, exist_ok=True)
        self.sock = os.path.join(run, "inspect.sock")
        env = dict(os.environ, KIT_CANVAS_DARK="1" if dark else "0", KIT_INSPECT=self.sock, KIT_WATCH_DRAWN=CONTENT, XDG_STATE_HOME=os.path.join(run, "state"))
        self.p = subprocess.Popen([NODE, os.path.join(KIT, "packages", "canvas", "node", "cli.mjs"), "dev", KIT], cwd=KIT, env=env,
                                  stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
        self.n = 0

    def call(self, op, **kw):
        r = line_call(self.sock, dict(op=op, **kw), 10)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r.get("ok")

    def all(self):
        return nodes(self.call("tree") or [], [])

    def node(self, id):
        return next((n for n in self.all() if n.get("id") == id), None)

    def open(self, title, want):
        for _ in range(600):
            try:
                e = next((n for n in self.all() if str(n.get("id", "")).startswith("entry:") and (n.get("label") or "").endswith(title)), None)
                if e:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        self.call("act", id=e["id"], action="press")
        for _ in range(100):
            time.sleep(0.1)
            try:
                if all(self.node(w) for w in want):
                    return
            except Exception:
                pass
        raise RuntimeError(f"{title}: {want} not shown")

    def screen(self, b, x, y):
        """Output coordinates of the point (x, y) in points from bounds b's top left."""
        o = window_rect(self.p.pid)
        return int(o["x"] + b[0] + x), int(o["y"] + b[1] + y)

    def strip(self, b, horizontal=False, keep=None, darker_only=False, clock=time.monotonic):
        """A picture of the bar's strip of the list at bounds b and a few columns (rows) beside
        it for the background: (t0, t1, alpha rows, scale). Alpha is the knob's (or track's)
        coverage of each pixel against the background, black over light, white over dark. The
        picture is kept as `keep`.png in the run folder when named. With `darker_only`, pixels
        lighter than the background count as nothing (in light mode the knob is darker than the
        list, and the page outside a rounded list's corners is lighter)."""
        self.n += 1
        p = os.path.join(self.run, f"{keep}.png" if keep else f"strip-{self.n:04}.png")
        if horizontal:
            rect = [b[0], b[1] + b[3] - STRIP - LEFT, b[2], STRIP + LEFT]
        else:
            rect = [b[0] + b[2] - STRIP - LEFT, b[1], STRIP + LEFT, b[3]]
        t0 = clock()
        self.call("snapshot", path=p, rect=rect)
        t1 = clock()
        w, h, rows = read_png(p)
        if not keep:
            os.remove(p)
        if horizontal:  # turned so the strip runs down the columns on the right, as a vertical one
            rows = [[rows[y][x] for y in range(h)] for x in range(w)]
        # Device pixels per point, from the picture's length along the strip (a rectangle at a
        # fractional place takes a pixel more across).
        s = round(len(rows) / (b[2] if horizontal else b[3]) * 4) / 4
        ref = int(LEFT * s) - 2
        out = []
        for r in rows:
            bg = r[ref][1]
            a = []
            for px in r[int(LEFT * s):]:
                g = px[1]
                if g <= bg:
                    a.append((bg - g) / bg if bg else 0.0)
                else:
                    a.append(0.0 if darker_only else (g - bg) / (255 - bg) if bg < 255 else 0.0)
            out.append(a)
        return t0, t1, out, s


def edge_column(alpha):
    """The column of the list's own edge in a strip picture: the rightmost column drawn darker
    than the rows beside it along most of its length (a container's border), or the picture's
    right end when there is none."""
    n = len(alpha)
    for x in range(len(alpha[0]) - 1, -1, -1):
        col = sorted(r[x] for r in alpha)
        if col[n // 2] > 0.02:
            return x
    return len(alpha[0])


def knob(alpha, s, floor=0.2, least=6):
    """The knob in a strip's alpha rows: None, or (top, length, width, right gap, alpha) in points.
    The knob is the longest run of rows whose strongest pixel (left of the list's edge) passes
    `floor`; its width is the coverage summed across its middle row, against that row's strongest
    pixel, and its gap is from its right side to the list's edge."""
    edge = edge_column(alpha)
    rows = [r[:edge] for r in alpha]
    best, run = (0, -1), None
    for y, r in enumerate(rows + [[0.0]]):
        if r and max(r) > floor:
            run = y if run is None else run
        elif run is not None:
            if y - run > best[1] - best[0] + 1:
                best = (run, y - 1)
            run = None
    top, bot = best
    if bot - top + 1 < least * s:  # a container's border or a row's edge, not a knob
        return None
    mid = rows[(top + bot) // 2]
    peak = max(mid)
    cover = [min(v / peak, 1.0) for v in mid]
    width = sum(c for c in cover if c > 0.15)
    right = len(mid) - 1 - max(i for i, c in enumerate(cover) if c > 0.5)
    return {"top": round(top / s, 2), "len": round((bot - top + 1) / s, 2), "width": round(width / s, 2),
            "gap": round(right / s, 2), "alpha": round(peak, 3)}


def track_alpha(alpha, k, s):
    """The faint track under the pointer, away from the knob: the median alpha of the strip's
    rows outside the knob, in its widest columns."""
    if not k:
        return 0.0
    lo, hi = int(k["top"] * s) - 4, int((k["top"] + k["len"]) * s) + 4
    edge = edge_column(alpha)
    vals = sorted(max(r[:edge]) for y, r in enumerate(alpha) if not lo <= y <= hi)
    return round(vals[len(vals) // 2], 3) if vals else 0.0


def offset(c, list_id, calib):
    """The list's scroll offset, from where its rows' labels are drawn; an empty list's, from where
    its empty text is, and a document editor's, from where its field is."""
    ns = nodes([c.node(list_id)], [])
    b = ns[0]["bounds"]
    for n in ns:
        m = re.match(r"(?:Row|Column) (\d+)$", n.get("label") or "")
        if m:
            i = int(m.group(1)) - 1
            if list_id == "bar-wide":
                return i * 96 - (n["bounds"][0] - b[0]) + calib
            return i * ROW - (n["bounds"][1] - b[1]) + calib
    for n in ns:
        if str(n.get("id", "")).endswith(("-empty", "-editor")):
            return calib - (n["bounds"][1] - b[1])
    return None


# The knob counts as full down to 0.08 under its strength. The fade-out is an ease-in-out, which has
# taken that much (16% of 0.5) at 0.28 of its time: a bar seen under full began to fade that long before.
FULL = 0.08
DIMMED_AT = 0.28
# What a frame's own error is worth: the content and the bar are drawn a frame at a time, and each
# end of the bar's time is known to the frame that drew it.
FRAMES = 2 / 60
# How far apart the two ends may be for a verdict: a hold 0.3 s off (0.4 or 1.0 for 0.7) is then
# always outside them.
TELLS = 0.25


def glide_hold(c, b, span, calib, strength, hold, fade, flick=(-16, 6, 8)):
    """How long the long list's bar stays at full strength once a flick's glide has stopped, as far
    as readings from outside can say: {"held": [least, most], ...} in seconds.

    - The app records where each frame it draws has the list's content, and when. The content
      stopped after the frame before its last change, and by the frame of that change (`stop`: how
      far apart those two are).
    - A picture takes time, and what it says is of some moment between its start and its end. The
      bar began to fade no earlier than DIMMED_AT of the fade before the start of the last picture
      that showed it full, and no later than that before the end of the first that did not.
    The bar's time lies between the closest and the farthest of these. The pictures begin once the
    content has been still for 0.1 s, so that they do not hold up its last frames.
    `late`: the app draws our pictures itself, so the fade can begin late by one of them.
    `rest` is where the content stopped: at an end of the list it sprang back, which is held for
    the plain hold and not a glide's."""
    pointer("scroll", 20000)  # to the end, the bar gone: room for the glide
    time.sleep(hold + fade + 0.5)
    place = lambda: c.call("drawn", id=CONTENT)["bounds"][1]
    first = prev = place()
    c.call("lists", record=True)
    pointer("swipe", *flick)
    start = since = time.time()
    while time.time() - start < 8 and (prev == first or time.time() - since < 0.1):
        at = place()
        if at != prev:
            prev, since = at, time.time()
    full, faint, late = None, None, 0.0
    start = time.time()
    while time.time() - start < 3:
        t0, t1, a, s = c.strip(b, clock=time.time)
        late = max(late, t1 - t0)
        kn = knob(a, s, floor=0.06)
        if kn is None or kn["alpha"] < strength - FULL:
            faint = t1
            break
        full = t0
        time.sleep(0.01)
    frames = [(f["at"] / 1000, f["nodes"][CONTENT]["rect"][1]) for f in c.call("lists", record=False)["drawn"] if CONTENT in f["nodes"]]
    changes = [(f[0], g[0]) for f, g in zip(frames, frames[1:]) if f[1] != g[1]]
    rest = round(offset(c, "bar-long", calib), 1)
    if not changes or faint is None:
        return {"held": None, "why": "the bar never faded" if changes else "no frame moved the content", "rest": rest, "frames": len(frames)}
    stop = changes[-1]
    dimmed = DIMMED_AT * fade
    return {"held": [round(full - dimmed - stop[1], 3) if full else 0.0, round(faint - dimmed - stop[0], 3)],
            "late": round(late, 3), "stop": round(stop[1] - stop[0], 3), "rest": rest, "moved_on": stop[1] > start,
            "at_an_end": not 1 < rest < span - 1}


def holds_after_glide(c, check, not_judged, b, span, calib, strength, hold, want, fade):
    """`scroll-bar.holds-after-glide`: the token's time must lie between the least and the most the
    readings leave, within a frame's error, and one picture's time on the side where the app is
    late for having drawn it. Nothing here grows with the machine's slowness but the distance
    between the two, and where that is too wide to tell a wrong hold, there is no verdict: up to
    three tries, then UNJUDGED."""
    tries = []
    for _ in range(3):
        g = glide_hold(c, b, span, calib, strength, hold, fade)
        tries.append(g)
        if g["held"] is None or g["at_an_end"]:
            break  # wrong on any machine
        least, most = g["held"]
        if not g["moved_on"] and most - least + g["late"] <= TELLS:
            break
    else:
        return not_judged("scroll-bar.holds-after-glide", "the readings lie too far apart to tell a wrong hold", {"tries": tries, "want": want})
    ok = g["held"] is not None and not g["at_an_end"] and g["held"][0] - g["late"] - FRAMES <= want <= g["held"][1] + FRAMES
    check("scroll-bar.holds-after-glide", ok, {**g, "want": want, "tries": len(tries)})


def shrinks(c, check, not_judged, list_id, rows, end, inset, minlen, hold, fade):
    """`scroll-bar.shrinks-past-an-end.<list>.<end>`: two fingers pull the list past `end` and
    rest there 0.6 s, then lift and it springs back; pictures of the strip all along. AppKit's
    rule (kit/docs/scrolling.md): the knob is `floor(track × (viewport − stretch) / content)`
    long, never under the least length, its end held at the track's end it is stretched past.
    Checked: while stretched the knob is shorter than at rest, by the rule within 2 points where
    the stretch can be read from the rows; its pinned end stays at the track's end; it grows back
    to its rest length."""
    b = c.node(list_id)["bounds"]
    H = b[3]
    content = rows * ROW
    span = content - H
    track = H - 2 * inset
    rest_len = max(minlen, math.floor(track * H / content + 1e-3))
    # The wheel to the end (a wheel does not stretch), then the bar gone.
    pointer("move", *c.screen(b, b[2] / 2, H / 2))
    time.sleep(0.15)
    pointer("scroll", -20000 if end == "top" else 20000)
    time.sleep(hold + fade + 0.5)
    calib = -(offset(c, list_id, 0) or 0) + (0 if end == "top" else span)
    start = time.monotonic()
    # 8 moves of 144 points 16 ms apart past the end, 0.6 s at rest, then the lift.
    pointer("swipe", -144 if end == "top" else 144, 8, 16, 600)
    seen = []
    while time.monotonic() - start < 1.6:
        # The offset read before and after the picture: the picture is of a moment between.
        o0 = offset(c, list_id, calib)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s, floor=0.1)
        o1 = offset(c, list_id, calib)
        st = [None if o is None else (-o if end == "top" else o - span) for o in (o0, o1)]
        if kn:
            seen.append((round(t1 - start, 3), kn["top"], kn["len"], *(None if x is None else round(x, 1) for x in st)))
    shrunk = [x for x in seen if x[2] < rest_len - 2]
    pinned = lambda x: abs(x[1] - inset) <= 1.0 if end == "top" else abs(x[1] + x[2] - (H - inset)) <= 1.0
    rule = lambda st: max(minlen, math.floor(track * (H - max(st, 0.0)) / content + 1e-3))
    # By the rule for a stretch between the two reads, within 2 points.
    off_rule = [x for x in shrunk if x[3] is not None and x[4] is not None
                and not min(rule(x[3]), rule(x[4])) - 2 <= x[2] <= max(rule(x[3]), rule(x[4])) + 2]
    loose = [x for x in seen if not pinned(x)]
    back = seen and abs(seen[-1][2] - rest_len) <= 1
    name = f"scroll-bar.shrinks-past-an-end.{list_id}.{end}"
    said = {"rest_len": rest_len, "shrunk_frames": len(shrunk), "shortest": min((x[2] for x in seen), default=None),
            "not_pinned": loose[:3], "off_the_rule": off_rule[:3], "frames": seen[:4] + seen[-2:]}
    is_right = not loose and not off_rule and back
    # A slow machine reads it less than three times while it is stretched: right each time is no proof then.
    stretched = [x for x in seen if x[3] is not None and x[4] is not None and max(rule(x[3]), rule(x[4])) < rest_len - 4]
    if is_right and 0 < len(shrunk) < 3 and all(x in shrunk for x in stretched):
        not_judged(name, "the readings lie too far apart: too few while the list was stretched", said)
    else:
        check(name, len(shrunk) >= 3 and is_right, said)
    time.sleep(hold + fade + 0.3)


def insets(c, check, inset, hold, fade):
    """The bar's insets, on the "Scroll bar: insets" entry: the knob never enters the room its
    track leaves at either end, at rest, dragged against an end and stretched past one. A list
    with 20 point continuous corners keeps its knob 14.5 points from each end (the corner's
    clearance, 20 - 5.5: kit/docs/scrolling.md, "Insets"); a list under a 44 point bar
    (scroll-bar-inset-t-11) starts it on the bar's edge and ends it 3.5 points from the end: its
    frame has a 10 point corner, 1 point beside and below the list (T2336)."""
    c.open("Scroll bar: insets", ["bar-round", "bar-under"])
    time.sleep(0.5)
    for list_id, ends in (("bar-round", (14.5, 14.5)), ("bar-under", (44, 3.5))):
        b = c.node(list_id)["bounds"]
        H = b[3]
        lo, hi = ends[0], H - ends[1]
        seen = {}
        # Only what is darker than the list counts (the check runs in light mode): the page
        # outside a rounded list's corners shows in the strip, lighter, and would read as knob.
        def shot(name=""):
            t0, t1, a, s = c.strip(b, keep=os.environ.get("KIT_KEEP_INSETS") and f"inset-{list_id}-{name}", darker_only=True)
            return a, s
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        time.sleep(0.15)
        # At rest just off the top, at the end, and stretched past each end.
        for name, act in (("near-top", ("scroll", 15)), ("end", ("scroll", 20000)), ("past-end", ("swipe", 144, 8, 16, 300)),
                          ("top", ("scroll", -20000)), ("past-top", ("swipe", -144, 8, 16, 300))):
            if name.startswith("past"):
                time.sleep(hold + fade + 0.3)
            pointer(*act)
            time.sleep(0.25 if name.startswith("past") else 0.1)
            a, s = shot(name)
            seen[name] = knob(a, s, floor=0.1)
            time.sleep(0.6 if name.startswith("past") else 0.0)
        # Dragged up past the top: the knob stops on the inset.
        time.sleep(0.2)
        pointer("scroll", 15)
        time.sleep(0.12)
        a, s = shot()
        kn = knob(a, s)
        if kn:
            gx, gy = c.screen(b, b[2] - 6, kn["top"] + kn["len"] / 2)
            pointer("move", gx, gy)
            time.sleep(0.12)
            pointer("down")
            for i in range(1, 8):
                pointer("move", gx, gy - 30 * i)
                time.sleep(0.03)
            a, s = shot()
            seen["dragged-up"] = knob(a, s)
            pointer("up")
        # The picture's knob reads a point low at the top (the place-near-top check's bias).
        out = {k: v and (v["top"], round(v["top"] + v["len"], 1)) for k, v in seen.items()}
        bad = [k for k, v in out.items() if v is None or v[0] < lo - 0.5 or v[1] > hi + 1.5]
        pinned = (out.get("past-top") and abs(out["past-top"][0] - lo) <= 1.5) and (out.get("past-end") and abs(out["past-end"][1] - hi) <= 1.5)
        check(f"scroll-bar.inset.{list_id}", not bad and pinned, {"want_between": [lo, hi], "knob_ends": out, "outside": bad})
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        time.sleep(hold + fade + 0.3)


def corners(c, check):
    """`scroll-bar.corner.<list>` (T176): a list whose bottom meets the rounded corners of a frame
    that clips it keeps its knob clear of them, so no pixel of the knob is cut by the curve: on
    the materials entry (a 12 point window) and a framed table (10 point corners, the 10,000-row
    entry), neither of which writes anything (T2336). By layout the tip is 6.5 points up from the
    materials list's end and 3.5 from the table list's; both lists stand on a half point, and the
    picture, at one pixel a point, reads 7.0 and 3.0. The knob is pictured
    in the middle of its track, away from any corner and below the materials entry's bar, and at
    the end. At the end its tip is the corner's clearance from the bottom (max(3, r - 5.5)), and
    its rounded tip is drawn as in the middle, pixel for pixel: the last rows of the knob, placed
    from its top (which no corner reaches) and the middle knob's length, in the knob's columns,
    within 0.15 of coverage. A curve that cuts the tip leaves pixels of it missing or covered by
    the frame's edge (0.25 and 0.5 apart with the clearance taken out; at most 0.1 with it)."""
    def picture(b, list_id, name):
        t0, t1, a, s = c.strip(b, keep=os.environ.get("KIT_KEEP_INSETS") and f"corner-{list_id}-{name}", darker_only=True)
        kn = knob(a, s, floor=0.1)
        if not kn:
            return None
        mid = a[round((kn["top"] + kn["len"] / 2) * s)]
        cols = [x for x, v in enumerate(mid) if v > 0.15 * kn["alpha"]]
        return {"knob": kn, "alpha": a, "s": s, "cols": range(max(0, cols[0] - 1), min(len(mid), cols[-1] + 2)),
                "from_bottom": round(len(a) / s - kn["top"] - kn["len"], 2)}

    def tip(p, length):
        """The last rows of a knob `length` device pixels long from the knob's top in picture p."""
        last = round(p["knob"]["top"] * p["s"]) + length - 1
        return [[p["alpha"][y][x] if 0 <= y < len(p["alpha"]) else 0.0 for x in p["cols"]] for y in range(last - 4, last + 2)]

    def show(list_id, y, step):
        """The list scrolled to y (or as far as it goes), then a wheel step to show the bar."""
        c.call("scroll", id=list_id, y=y)
        time.sleep(0.2)
        pointer("scroll", -step)
        time.sleep(0.1)
        pointer("scroll", step)
        time.sleep(0.25)

    for title, list_id, clear, mid_y in (("Materials: a bar over scrolling content", "mat-bar-scroller", 7.0, 400),
                                         ("Table: 10,000 rows", "table-long-list", 3.0, 120000)):
        c.open(title, [list_id])
        time.sleep(0.5)
        b = c.node(list_id)["bounds"]
        pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
        time.sleep(0.15)
        show(list_id, mid_y, 15)
        mid = picture(b, list_id, "middle")
        time.sleep(1.5)
        show(list_id, 10_000_000, 15)
        end = picture(b, list_id, "end")
        diff = None
        if mid and end:
            n = round(mid["knob"]["len"] * mid["s"])
            diff = round(max(abs(u - v) for ru, rv in zip(tip(mid, n), tip(end, n)) for u, v in zip(ru, rv)), 3)
        away = mid and mid["from_bottom"] > clear + 20
        check(f"scroll-bar.corner.{list_id}", bool(end and away and abs(end["from_bottom"] - clear) <= 0.5 and diff is not None and diff <= 0.15),
              {"clearance": clear, "end_from_bottom": end and end["from_bottom"], "tip_differs_by": diff,
               "knob_middle": mid and mid["knob"], "knob_at_end": end and end["knob"]})
        time.sleep(1.5)


def frames(c, check):
    """`scroll-bar.corner.frame-<list>` (T2336): on the "Scroll bar: frames" entry, where each
    bar's knob ends at the top and at the end of its list, with nothing written by the entry. A
    16 point corner asks 10.5 points (16 - 5.5) of a list that meets it, 4 points further in 6.5,
    none of one under a header; of two frames the larger counts, a box that paints nothing has no
    corner, and a content inset counts only where something lies over it."""
    want = {"flush": (10.5, 10.5), "header": (0, 10.5), "short": (10.5, 6.5), "nested": (10.5, 10.5),
            "bare": (0, 0), "room": (0, 0), "over": (44, 0)}
    c.open("Scroll bar: frames", [f"frame-{k}" for k in want])
    time.sleep(0.5)
    for name, ends in want.items():
        list_id = f"frame-{name}"
        b = c.node(list_id)["bounds"]
        pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
        time.sleep(0.15)
        got = []
        for y, step in ((0, -15), (10_000_000, 15)):
            # To the end, then a step away and back again, which shows the bar there.
            c.call("scroll", id=list_id, y=y)
            time.sleep(0.2)
            pointer("scroll", -step)
            time.sleep(0.1)
            pointer("scroll", step)
            time.sleep(0.25)
            a, s = c.strip(b, keep=os.environ.get("KIT_KEEP_INSETS") and f"{list_id}-{step}", darker_only=True)[2:]
            kn = knob(a, s, floor=0.1)
            got.append(kn and round(kn["top"] if y == 0 else b[3] - kn["top"] - kn["len"], 1))
        # The picture's knob reads up to a point low at the top (the insets check's bias).
        ok = all(g is not None and abs(g - w) <= 1.5 for g, w in zip(got, ends))
        check(f"scroll-bar.corner.frame-{name}", ok, {"want_from_ends": ends, "got": got})
        time.sleep(1.5)


def fields(c, check, hold, fade):
    """`scroll-bar.field.*` (T2738): on the "Scroll bar: fields" entry, a multi-line field that
    scrolls by itself has the bar of a scroll area. A page filling a card of 16 point corners
    ends its knob 10.5 points from each end, a bordered text area 3. With a character selected,
    the knob is dragged and the track pressed: the text moves under it, and what is typed next
    replaces the selection, so neither moved it nor took the focus. The bar of a list beside the
    field still takes the focus from it. A selection dragged past the edge still
    scrolls. A short text, a growing field that fits and a single-line field have no bar."""
    c.open("Scroll bar: fields", ["box-page", "box-area", "field-short", "field-grow", "field-one", "bar-outside"])
    time.sleep(0.5)
    # A field's own bounds are its whole text's, so the box it shows through is read from around it.
    boxes = {id: c.node(f"box-{id[6:]}")["bounds"] for id in ("field-page", "field-area")}

    def shot(b, floor=0.1):
        t0, t1, a, s = c.strip(b, darker_only=True)
        kn = knob(a, s, floor=floor)
        # (Only what has a knob's width and place: a text's ink and a selection reach the strip too.)
        if not kn or not 4 <= kn["width"] <= 12 or kn["gap"] > 5:
            return None
        return {**kn, "from_bottom": round(len(a) / s - kn["top"] - kn["len"], 2)}

    def wheel(b, *steps):
        pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
        time.sleep(0.15)
        for step in steps:
            pointer("scroll", step)
            time.sleep(0.1)
        time.sleep(0.2)
        return shot(b)

    for id, clear in (("field-page", 10.5), ("field-area", 3.0)):
        b = boxes[id]
        rest = shot(b)
        top = wheel(b, 15, -20000)
        end = wheel(b, 20000)
        ok = rest is None and top and end and abs(top["top"] - clear) <= 1.0 and abs(end["from_bottom"] - clear) <= 1.0 and top["from_bottom"] > 50
        check(f"scroll-bar.field.ends.{id}", bool(ok), {"clearance": clear, "at_rest": rest, "at_top": top, "at_end": end})
        time.sleep(hold + fade + 0.3)

        # The bar is laid over the text: left of its strip, the same pixels with it and without.
        def text():
            p = os.path.join(c.run, "field-text.png")
            c.call("snapshot", path=p, rect=[b[0], b[1], b[2] - STRIP, b[3]])
            return read_png(p)[2]

        wheel(b, -15)  # (back from the end: a wheel past it moves nothing and shows no bar)
        shown, with_bar = shot(b), text()
        time.sleep(hold + fade + 0.3)
        gone, without = shot(b), text()
        check(f"scroll-bar.field.text-unmoved.{id}", bool(shown and gone is None and with_bar == without), {"knob": shown, "after": gone, "same": with_bar == without})

    for id in ("field-short", "field-grow", "field-one"):
        b = c.node(id)["bounds"]
        kn = wheel(b, 30)
        check(f"scroll-bar.field.none.{id}", kn is None, kn)

    b = boxes["field-page"]
    value = lambda: c.node("field-page")["value"]
    wheel(b, -20000)
    time.sleep(hold + fade + 0.3)
    pointer("move", *c.screen(b, b[2] / 2, 20))
    time.sleep(0.15)
    pointer("click")
    time.sleep(0.6)
    typed("A")
    wait_for(lambda: "A" in value())
    line = next((row for row in value().split("\n") if "A" in row), "")
    at = value().index("A") if "A" in value() else 0

    def grab():
        """The bar shown at the list's top, and its knob."""
        return wheel(b, 15, -20000)

    kn = grab()
    if not kn:
        check("scroll-bar.field.drag", False, "no knob")
        check("scroll-bar.field.track-press", False, "no knob")
    else:
        x = b[2] - kn["gap"] - kn["width"] / 2
        chord("shift", "Left")
        gx, gy = c.screen(b, x, kn["top"] + kn["len"] / 2)
        pointer("move", gx, gy)
        time.sleep(0.15)
        pointer("down")
        for i in range(1, 11):
            pointer("move", gx, gy + 10 * i)
            time.sleep(0.03)
        pointer("up")
        time.sleep(0.2)
        moved = shot(b)
        typed("B")
        wait_for(lambda: "B" in value())
        got = value()[at:at + 2]
        check("scroll-bar.field.drag", bool(moved and moved["top"] - kn["top"] > 80 and got[:1] == "B" and "A" not in value()),
              {"knob": kn, "after_drag": moved, "typed_after": got, "line": line})

        chord("shift", "Left")
        kn = grab()
        pointer("move", *c.screen(b, x, min(b[3] - 20, kn["top"] + kn["len"] + 60) if kn else b[3] - 20))
        time.sleep(0.15)
        pointer("click")
        time.sleep(0.6)
        moved = shot(b)
        typed("C")
        wait_for(lambda: "C" in value())
        got = value()[at:at + 2]
        check("scroll-bar.field.track-press", bool(kn and moved and moved["top"] > kn["top"] + 10 and got[:1] == "C" and "B" not in value()),
              {"knob": kn, "after_press": moved, "typed_after": got})

    # The bar of a scroll area beside the field does what it always did: the field loses the
    # focus, and what is typed next does not reach it.
    o = c.node("bar-outside")["bounds"]
    out = {}
    for how, key, lost in (("press", "D", "E"), ("drag", "F", "G")):
        pointer("move", *c.screen(b, b[2] / 2, 20))
        time.sleep(0.15)
        pointer("click")
        time.sleep(0.6)
        typed(key)
        wait_for(lambda: key in value())
        kn = wheel(o, 15, -20000)
        if kn:
            gx, gy = c.screen(o, o[2] - kn["gap"] - kn["width"] / 2, kn["top"] + kn["len"] / 2)
            if how == "press":
                pointer("move", gx, gy + kn["len"] / 2 + 60)
                time.sleep(0.15)
                pointer("click")
            else:
                pointer("move", gx, gy)
                time.sleep(0.15)
                pointer("down")
                pointer("move", gx, gy + 60)
                pointer("up")
            time.sleep(0.6)
        typed(lost)
        time.sleep(0.6)
        out[how] = {"knob": kn, "typed_in_field": key in value(), "typed_after_reached_it": lost in value()}
    check("scroll-bar.field.outside", all(x["knob"] and x["typed_in_field"] and not x["typed_after_reached_it"] for x in out.values()), out)

    # A selection dragged past the bottom edge scrolls the text, as before.
    kn = grab()
    pointer("move", *c.screen(b, b[2] / 2, 20))
    time.sleep(0.15)
    pointer("down")
    for y in (b[3] / 2, b[3] + 30, b[3] + 40, b[3] + 30, b[3] + 40):
        pointer("move", *c.screen(b, b[2] / 2, y))
        time.sleep(0.15)
    moved = shot(b)
    pointer("up")
    check("scroll-bar.field.selection-scrolls", bool(kn and moved and moved["top"] > kn["top"] + 3), {"before": kn, "after": moved})
    time.sleep(hold + fade + 0.3)


def bounces(c, check, hold, fade, entry="Bounce when it fits", on=("bounce-on",), off=("bounce-off",), long="bounce-long", name="bounce.always"):
    """`bounce.always`: on the "Bounce when it fits" entry, two fingers drag 960 points (8 moves
    of 120, 16 ms apart), rest 0.3 s and lift, down and then up, over a 5 row list with
    bounce-always-y, the same list without, and a 100 row list at its top. The stretch is read
    from where the rows are drawn. The list that bounces stretches as far as the long list does
    at its top (within 15%), both ways, and returns to rest with no bar; the other never moves."""
    c.open(entry, [*on, *off, long])
    time.sleep(0.5)
    out = {}
    for list_id in (long, *on, *off):
        b = c.node(list_id)["bounds"]
        pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
        time.sleep(0.15)
        calib = -(offset(c, list_id, 0) or 0)
        for way, dy in (("down", -120), ("up", 120)):
            if list_id == long and way == "up":
                continue  # the long list scrolls that way
            start = time.monotonic()
            pointer("swipe", dy, 8, 16, 300)
            deepest, bar = 0.0, False
            while time.monotonic() - start < 0.5:
                o = offset(c, list_id, calib) or 0.0
                deepest = max(deepest, abs(o))
                t0, t1, a, s = c.strip(b)
                bar = bar or knob(a, s) is not None
            time.sleep(hold + fade)
            rest = offset(c, list_id, calib)
            out[f"{list_id}.{way}"] = {"deepest": round(deepest, 1), "rest": rest, "bar": bar}
    ref = out[f"{long}.down"]["deepest"]
    ons = [out[f"{i}.{w}"] for i in on for w in ("down", "up")]
    offs = [out[f"{i}.{w}"] for i in off for w in ("down", "up")]
    ok = ref > 10 and all(abs(x["deepest"] - ref) <= 0.15 * ref and abs(x["rest"] or 0) < 0.5 and not x["bar"] for x in ons) \
        and all(x["deepest"] < 0.5 for x in offs)
    check(name, ok, out)


def editor(c, check):
    """`bounce.always.editor.*`: on the same entry, the editor of one line that bounces is still a
    field: a press takes the caret, a drag of the pointer selects text and moves nothing, and what
    is typed replaces the selection. The editor of 100 lines that bounces still has its bar."""
    b = c.node("de-on")["bounds"]
    value = lambda: c.node("de-on-editor")["value"]
    top = c.node("de-on-editor")["bounds"][1]
    pointer("move", *c.screen(b, b[2] - 8, 30))
    time.sleep(0.15)
    pointer("down")
    moved = 0.0
    for x in (b[2] / 2, 60, 2):
        pointer("move", *c.screen(b, x, 30))
        time.sleep(0.15)
        moved = max(moved, abs(c.node("de-on-editor")["bounds"][1] - top))
    pointer("up")
    time.sleep(0.2)
    typed("Z")
    wait_for(lambda: "Z" in value())
    check("bounce.always.editor.selects", value() == "Z" and moved < 0.5, {"value": value(), "moved": moved})

    b = c.node("de-many")["bounds"]
    pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
    time.sleep(0.15)
    pointer("scroll", 15)
    time.sleep(0.2)
    t0, t1, a, s = c.strip(b, darker_only=True)
    kn = knob(a, s, floor=0.1)
    check("bounce.always.editor.long-bar", bool(kn and 4 <= kn["width"] <= 12), kn)


def grid_offset(c, scroll_id):
    """A "Panning both ways" grid's offset [x, y], from where its cells' labels ("c, r", 80 points
    a cell) are drawn."""
    ns = nodes([c.node(scroll_id)], [])
    b = ns[0]["bounds"]
    for n in ns:
        m = re.match(r"(\d+), (\d+)$", n.get("label") or "")
        if m:
            col, row = int(m.group(1)) - 1, int(m.group(2)) - 1
            # The label is centred in its cell.
            cx, cy = n["bounds"][0] + n["bounds"][2] / 2, n["bounds"][1] + n["bounds"][3] / 2
            return [col * 80 + 40 - (cx - b[0]), row * 80 + 40 - (cy - b[1])]
    return None


def panning(c, check, hold, fade):
    """`pan.live.locked` and `pan.live.free`: on the "Panning both ways" entry, two fingers move
    diagonally (8 moves of 144 right and 72 down, 16 ms apart), rest 0.3 s and lift, over each grid.
    The locked grid moves along one axis only; the free one along both, in the fingers'
    proportion (2:1, within 25%), and stays where they left it."""
    c.open("Panning both ways", ["pan-locked", "pan-free"])
    time.sleep(0.5)
    out = {}
    for scroll_id in ("pan-locked", "pan-free"):
        b = c.node(scroll_id)["bounds"]
        pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
        time.sleep(0.15)
        before = grid_offset(c, scroll_id)
        pointer("swipe2", 144, 72, 8, 16, 300)
        time.sleep(hold + fade)
        after = grid_offset(c, scroll_id)
        out[scroll_id] = {"before": before, "after": after}
    def moved(k):
        o = out[k]
        return [abs(a - b) for a, b in zip(o["after"], o["before"])] if o["before"] and o["after"] else None
    lk, fr = moved("pan-locked"), moved("pan-free")
    check("pan.live.locked", bool(lk) and max(lk) > 20 and min(lk) < 0.5, {**out["pan-locked"], "moved": lk})
    check("pan.live.free", bool(fr) and min(fr) > 10 and abs(fr[0] / fr[1] - 2) <= 0.5, {**out["pan-free"], "moved": fr})


def run(check, not_judged):
    k = tokens()
    w, hw, edge, minlen = k["width"], k["width-hover"], k["edge"], k["min-length"]
    # The lists here have no rounded corners of their own and no content inset: the track runs
    # to both ends (T176: "When there are no rounded corners, the scrollbar insets should be 0").
    # The token --scroll-bar-inset is the gap at an end with a rounded corner (the insets entry).
    inset = 0.0
    hold, fade = k["hold"], k["fade-out"]
    hold_glide, hold_leave, page, page_glide = k["hold-glide"], k["hold-leave"], k["page"], k["page-glide"]
    slack = 0.12
    c = Canvas(os.path.join(run_folder(), "scroll-bar"))
    try:
        c.open("Scroll bar", ["bar-long", "bar-short", "bar-none", "bar-wide"])
        time.sleep(0.5)
        b = c.node("bar-long")["bounds"]
        H = b[3]
        calib = -offset(c, "bar-long", 0)
        content = 100 * ROW
        span = content - H
        track = H - 2 * inset
        # AppKit's knob in whole points: the share of the track floored, the place rounded.
        length = max(minlen, math.floor(track * H / content + 1e-3))
        travel = track - length

        # At rest, and with the pointer alone at the edge: nothing.
        t0, t1, a, s = c.strip(b)
        check("scroll-bar.hidden-at-rest", knob(a, s) is None, knob(a, s))
        pointer("move", *c.screen(b, b[2] - 4, H / 2))
        time.sleep(0.6)
        t0, t1, a, s = c.strip(b)
        check("scroll-bar.pointer-alone-shows-nothing", knob(a, s) is None, knob(a, s))

        # A scroll shows it at once, at full strength, in the measured place and size.
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        time.sleep(0.2)
        # (Late is a picture begun 0.25 s after the event that has no bar, not a picture slow to take.)
        pointer("scroll", 15)
        te = time.monotonic()
        first, without = None, None
        for _ in range(20):
            t0, t1, a, s = c.strip(b)
            first = knob(a, s)
            if first:
                break
            without = round(t0 - te, 3)
        thumb_alpha = 0.5
        check("scroll-bar.shown-at-first-event", first and (without is None or without < 0.25) and abs(first["alpha"] - thumb_alpha) < 0.08,
              {"last_picture_without_it_at_s": without, "knob": first})

        def placed(name):
            time.sleep(0.25)
            off = offset(c, "bar-long", calib)
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s)
            top = inset + round(travel * (off / span if span else 0))
            ok = kn and abs(kn["width"] - w) <= 0.5 and abs(kn["gap"] - edge) <= 0.5 and abs(kn["len"] - length) <= 0.6 and abs(kn["top"] - top) <= 1.0
            # (A list at a fractional place draws its whole-point knob across pixel rows: its top
            # reads within a point.)
            check(name, ok, {"offset": off, "want": {"top": round(top, 2), "len": round(length, 2), "width": w, "gap": edge}, "knob": kn, "list_top": b[1]})
            return kn

        placed("scroll-bar.place-near-top")
        for _ in range(4):
            pointer("scroll", 60)
            time.sleep(0.03)
        placed("scroll-bar.place-mid")

        # Gone by hold + fade after the last scroll, full until the hold, fading between. (A knob
        # fainter than 0.06 counts as gone: the rows' own shading is about that.) The app took the
        # scroll after it was sent and by the end of the reading that saw the list moved: too early
        # is counted from the first, too late from the second.
        was = offset(c, "bar-long", calib)
        sent = time.monotonic()
        pointer("scroll", 15)
        while offset(c, "bar-long", calib) == was and time.monotonic() - sent < 1:
            pass
        last = time.monotonic()
        seen = []
        while time.monotonic() - last < hold + fade + 0.6:
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s, floor=0.06)
            seen.append((round(t0 - last, 3), round(t1 - sent, 3), kn["alpha"] if kn else 0.0))
        wrong = [x for x in seen if (x[1] < hold - slack and x[2] < thumb_alpha - 0.08) or (x[0] > hold + fade + slack and x[2] > 0.0)]
        between = [x for x in seen if 0.08 < x[2] < thumb_alpha - 0.08]
        gone = next((x[0] for x in seen if x[2] == 0.0), None)
        check("scroll-bar.holds-then-fades", seen and not wrong and gone is not None, {"gone_after_s": gone, "between": len(between), "wrong": wrong[:4], "want": [hold, hold + fade]})

        # To the end: the knob at the track's end, pictured as the list gets there (wheel events
        # past the end move nothing, and the hold counts from the last move).
        for _ in range(60):
            pointer("scroll", 120)
            time.sleep(0.02)
            if offset(c, "bar-long", calib) >= span - 0.5:
                break
        time.sleep(0.15)
        off = offset(c, "bar-long", calib)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s)
        check("scroll-bar.place-at-end", kn and abs(kn["top"] + kn["len"] - (H - inset)) <= 1.0, {"offset": off, "span": span, "knob": kn, "want_end": H - inset})

        # The pointer over a shown bar's strip, away from the knob: widened, a faint track, held.
        pointer("scroll", -15)
        time.sleep(0.1)
        pointer("move", *c.screen(b, b[2] - 5, 12))
        time.sleep(0.35)
        t0, t1, a, s = c.strip(b, keep="hover")
        kn = knob(a, s)
        tr = track_alpha(a, kn, s)
        check("scroll-bar.widens-under-pointer", kn and abs(kn["width"] - hw) <= 0.6 and abs(kn["gap"] - edge) <= 0.5 and 0.02 <= tr <= 0.09,
              {"knob": kn, "track_alpha": tr, "want": {"width": hw, "gap": edge, "track": 0.05}})
        time.sleep(hold + fade + 0.3)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s)
        check("scroll-bar.held-while-pointer-over", kn is not None, kn)
        # (Too late is a picture begun after the limit that still has the bar; the first without it
        # may have begun long after the bar went.)
        moved = time.monotonic()
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        left = time.monotonic()
        gone, shown, early = None, 0.0, []
        while time.monotonic() - moved < hold_leave + fade + 1.5:
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s, floor=0.06)
            if t1 - moved < hold_leave - slack and (kn is None or kn["alpha"] < thumb_alpha - 0.08):
                early.append(round(t1 - moved, 3))
            if kn is None:
                gone = round(t0 - moved, 3)
                break
            shown = round(t0 - left, 3)
        check("scroll-bar.fades-after-pointer-leaves", gone is not None and not early and shown <= hold_leave + fade + slack + 0.1,
              {"gone_after_s": gone, "last_shown_at_s": shown, "faded_early_at": early[:3], "want": [hold_leave, hold_leave + fade]})

        # Dragging the knob moves the list by the drag times the ratio of the list's travel to
        # the knob's.
        pointer("scroll", -15)
        time.sleep(0.15)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s)
        before = offset(c, "bar-long", calib)
        gx, gy = c.screen(b, b[2] - edge - w / 2, kn["top"] + kn["len"] / 2)
        pointer("move", gx, gy)
        time.sleep(0.15)
        pointer("down")
        for i in range(1, 11):
            pointer("move", gx, gy - 8 * i)
            time.sleep(0.03)
        pointer("up")
        time.sleep(0.3)
        after = offset(c, "bar-long", calib)
        want = -80 * span / travel
        got = after - before
        check("scroll-bar.drag", abs(got - want) <= abs(want) * 0.05 + 2, {"before": before, "after": after, "moved": round(got, 1), "want": round(want, 1)})

        # A press on the track below the knob: a page (or, if the platform asks for it, a jump).
        pointer("scroll", -15)
        time.sleep(0.15)
        before = offset(c, "bar-long", calib)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s)
        y = min(H - inset - 4, kn["top"] + kn["len"] + 40)
        pointer("move", *c.screen(b, b[2] - edge - w / 2, y))
        time.sleep(0.15)
        pointer("click")
        # The page glides there: part of the way a frame or two in, all of it by the glide's end.
        time.sleep(0.05)
        during = offset(c, "bar-long", calib)
        time.sleep(page_glide + 0.5)
        after = offset(c, "bar-long", calib)
        want = min(before + H - page, span) - before
        check("scroll-bar.track-click", abs(after - before - want) <= 1.0 and before < during < before + want,
              {"before": before, "during": during, "after": after, "moved": round(after - before, 1), "want": want})

        # Fingers that rest before lifting: the hold counts from the lift, not the last move.
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        time.sleep(hold_leave + fade + 0.3)  # the bar gone first
        sent = time.monotonic()
        pointer("swipe", -24, 6, 16, 400)  # 6 moves of 24 points, then 0.4 s at rest, then the lift
        lift = sent + 6 * 0.016 + 0.4  # the input tool plays it after the command returns
        time.sleep(max(0.0, lift + 0.1 - time.monotonic()))
        late = []
        while time.monotonic() - lift < hold - slack:
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s, floor=0.06)
            # A picture that ends after the hold may rightly show it fading.
            if t1 - lift < hold - slack and (kn is None or kn["alpha"] < thumb_alpha - 0.08):
                late.append(round(t1 - lift, 3))
        check("scroll-bar.holds-from-lift", not late, {"faded_before_hold_from_lift_at": late[:3], "want_hold_from_lift": hold})

        # A flick: our own glide, and the bar held for its own time after the content stops.
        holds_after_glide(c, check, not_judged, b, span, calib, thumb_alpha, hold, hold_glide, fade)

        # Stretched past an end, the knob shrinks by what the stretch leaves empty, held to that
        # end, while pulled and while it springs back: the long list and the short one (a long
        # knob), at the top and at the bottom.
        time.sleep(hold + fade + 0.3)
        for list_id, rows in (("bar-long", 100), ("bar-short", 14)):
            for end in ("top", "bottom"):
                shrinks(c, check, not_judged, list_id, rows, end, inset, minlen, hold, fade)

        # The list without a bar, and the horizontal strip.
        bn = c.node("bar-none")["bounds"]
        pointer("move", *c.screen(bn, bn[2] / 2, bn[3] / 2))
        time.sleep(0.15)
        pointer("scroll", 30)
        time.sleep(0.05)
        t0, t1, a, s = c.strip(bn)
        check("scroll-bar.off-by-prop", knob(a, s) is None, knob(a, s))
        # The horizontal strip: a sideways wheel over a list that scrolls only sideways.
        bw = c.node("bar-wide")["bounds"]
        before = offset(c, "bar-wide", 0)
        pointer("move", *c.screen(bw, bw[2] / 2, bw[3] / 2))
        time.sleep(0.15)
        pointer("hscroll", 30)
        time.sleep(0.05)
        t0, t1, a, s = c.strip(bw, horizontal=True, keep="wide")
        kn = knob(a, s)
        check("scroll-bar.horizontal", kn and abs(kn["width"] - w) <= 0.5 and abs(kn["gap"] - edge) <= 0.5,
              {"knob": kn, "moved": (offset(c, "bar-wide", 0) or 0) - (before or 0)})

        # Dark: white at the dark alpha.
        c.call("appearance", dark=True)
        time.sleep(0.4)
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        time.sleep(0.1)
        pointer("scroll", -15)  # up: the list was left at its end
        time.sleep(0.08)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s)
        check("scroll-bar.dark", kn and abs(kn["alpha"] - 0.55) < 0.08 and abs(kn["width"] - w) <= 0.5, kn)

        # The insets, in the light appearance.
        c.call("appearance", dark=False)
        time.sleep(0.4)
        insets(c, check, inset, hold, fade)
        corners(c, check)
        frames(c, check)
        fields(c, check, hold, fade)
        bounces(c, check, hold, fade)
        bounces(c, check, hold, fade, "Bounce when it fits: lists", ("bl-on", "bt-on"), ("bl-off", "bt-off"), "bl-long", "bounce.always.lists")
        bounces(c, check, hold, fade, "Bounce when it fits: empty", ("el-on", "et-on"), ("el-off", "et-off"), "el-long", "bounce.always.empty")
        bounces(c, check, hold, fade, "Bounce when it fits: editor", ("de-on",), ("de-off",), "de-long", "bounce.always.editor")
        editor(c, check)
        panning(c, check, hold, fade)
    finally:
        os.killpg(c.p.pid, signal.SIGTERM)
        c.p.wait(10)
