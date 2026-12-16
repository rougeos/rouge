"""The overlay scroll bar, read from pictures (kit/docs/scrolling.md, "The overlay scroll bar"):
the canvas's "Scroll bar" entry, driven with compositor input, its lists' right edges pictured
through our inspect interface and the knob found in the pixels. Each check compares what is
drawn with the --scroll-bar-* tokens of kit/design/theme.css, allowing for the time a picture
takes, so a loaded machine makes a check looser, never wrong.

Used by tests/conformance/run.py (`--only scroll-bar`)."""
import os, re, signal, subprocess, time

from kitapp import NODE, RUN, line_call, pointer, window_rect

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
ROW = 28  # the entry's row height (h-7)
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
        env = dict(os.environ, KIT_CANVAS_DARK="1" if dark else "0", KIT_INSPECT=self.sock, XDG_STATE_HOME=os.path.join(run, "state"))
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

    def strip(self, b, horizontal=False, keep=None):
        """A picture of the bar's strip of the list at bounds b and a few columns (rows) beside
        it for the background: (t0, t1, alpha rows, scale). Alpha is the knob's (or track's)
        coverage of each pixel against the background, black over light, white over dark. The
        picture is kept as `keep`.png in the run folder when named."""
        self.n += 1
        p = os.path.join(self.run, f"{keep}.png" if keep else f"strip-{self.n:04}.png")
        if horizontal:
            rect = [b[0], b[1] + b[3] - STRIP - LEFT, b[2], STRIP + LEFT]
        else:
            rect = [b[0] + b[2] - STRIP - LEFT, b[1], STRIP + LEFT, b[3]]
        t0 = time.monotonic()
        self.call("snapshot", path=p, rect=rect)
        t1 = time.monotonic()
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
                    a.append((g - bg) / (255 - bg) if bg < 255 else 0.0)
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
    """The list's scroll offset, from where its rows' labels are drawn."""
    ns = nodes([c.node(list_id)], [])
    b = ns[0]["bounds"]
    for n in ns:
        m = re.match(r"(?:Row|Column) (\d+)$", n.get("label") or "")
        if m:
            i = int(m.group(1)) - 1
            if list_id == "bar-wide":
                return i * 96 - (n["bounds"][0] - b[0]) + calib
            return i * ROW - (n["bounds"][1] - b[1]) + calib
    return None


def run(check):
    k = tokens()
    w, hw, edge, inset, minlen = k["width"], k["width-hover"], k["edge"], k["inset"], k["min-length"]
    hold, fade = k["hold"], k["fade-out"]
    slack = 0.12
    c = Canvas(os.path.join(RUN, "scroll-bar"))
    try:
        c.open("Scroll bar", ["bar-long", "bar-short", "bar-none", "bar-wide"])
        time.sleep(0.5)
        b = c.node("bar-long")["bounds"]
        H = b[3]
        calib = -offset(c, "bar-long", 0)
        content = 300 * ROW
        span = content - H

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
        te = time.monotonic()
        pointer("scroll", 15)
        first = None
        for _ in range(20):
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s)
            if kn:
                first = (round(t1 - te, 3), kn)
                break
        thumb_alpha = 0.5
        check("scroll-bar.shown-at-first-event", first and first[0] < 0.25 and abs(first[1]["alpha"] - thumb_alpha) < 0.08,
              {"after_s": first and first[0], "knob": first and first[1]})

        def placed(name):
            time.sleep(0.25)
            off = offset(c, "bar-long", calib)
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s)
            track = H - 2 * inset
            length = max(minlen, track * H / content)
            top = inset + (track - length) * (off / span if span else 0)
            ok = kn and abs(kn["width"] - w) <= 0.5 and abs(kn["gap"] - edge) <= 0.5 and abs(kn["len"] - length) <= 1.5 and abs(kn["top"] - top) <= 1.5
            check(name, ok, {"offset": off, "want": {"top": round(top, 2), "len": round(length, 2), "width": w, "gap": edge}, "knob": kn})
            return kn

        placed("scroll-bar.place-near-top")
        for _ in range(12):
            pointer("scroll", 60)
            time.sleep(0.03)
        placed("scroll-bar.place-mid")

        # Gone by hold + fade after the last scroll, full until the hold, fading between. (A knob
        # fainter than 0.06 counts as gone: the rows' own shading is about that.)
        pointer("scroll", 15)
        last = time.monotonic()
        seen = []
        while time.monotonic() - last < hold + fade + 0.6:
            t0, t1, a, s = c.strip(b)
            kn = knob(a, s, floor=0.06)
            seen.append((round(t0 - last, 3), round(t1 - last, 3), kn["alpha"] if kn else 0.0))
        wrong = [x for x in seen if (x[1] < hold - slack and x[2] < thumb_alpha - 0.08) or (x[0] > hold + fade + slack and x[2] > 0.0)]
        between = [x for x in seen if 0.08 < x[2] < thumb_alpha - 0.08]
        gone = next((x[0] for x in seen if x[2] == 0.0), None)
        check("scroll-bar.holds-then-fades", seen and not wrong and gone is not None, {"gone_after_s": gone, "between": len(between), "wrong": wrong[:4], "want": [hold, hold + fade]})

        # To the end: the knob at the track's end.
        for _ in range(60):
            pointer("scroll", 120)
            time.sleep(0.02)
        time.sleep(0.4)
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
        moved = time.monotonic()
        pointer("move", *c.screen(b, b[2] / 2, H / 2))
        gone = None
        while time.monotonic() - moved < 2.5:
            t0, t1, a, s = c.strip(b)
            if knob(a, s, floor=0.06) is None:
                gone = round(t0 - moved, 3)
                break
        check("scroll-bar.fades-after-pointer-leaves", gone is not None and gone <= hold + fade + 0.3, {"gone_after_s": gone})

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
        travel = (H - 2 * inset) - max(minlen, (H - 2 * inset) * H / content)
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
        time.sleep(0.6)
        after = offset(c, "bar-long", calib)
        check("scroll-bar.track-click", after > before, {"before": before, "after": after, "moved": after - before, "page": H})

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
        pointer("scroll", 15)
        time.sleep(0.08)
        t0, t1, a, s = c.strip(b)
        kn = knob(a, s)
        check("scroll-bar.dark", kn and abs(kn["alpha"] - 0.55) < 0.08 and abs(kn["width"] - w) <= 0.5, kn)
    finally:
        os.killpg(c.p.pid, signal.SIGTERM)
        c.p.wait(10)
