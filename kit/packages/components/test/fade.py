#!/usr/bin/env python3
"""The scroll fade (`scroll-fade-*`; kit_core::scroll_fade, packages/style/README.md, "Scroll
fade"), read from drawn frames of test/app/fade.tsx: scrollers of solid black content on white.

- `fade.length.*`: each scroller is moved to a set of offsets (0, 48, 96, the middle, 48 before
  the end, the end) and pictured; the fade's length at each end is the run of rows from the edge
  that are not yet fully black (a linear ramp of w device pixels leaves about w such rows). It
  must be the rule's length for that end's hidden extent, within a device pixel and a half.
- `fade.fits`: a scroller whose content fits shows the two minimums (4 pt).
- `fade.zero`: with a minimum of 0, the edge at rest is hard: its first row is fully black.
- `fade.inset`: with scroll-fade-inset-e-4, the 16 pt above the bottom edge are clear (white),
  and the fade ends there (its share is of the 184 pt left inside the inset).
- `fade.plain`: a scroller without the fade keeps hard edges.
- `fade.horizontal`: a horizontal scroller fades at its start and end.
- `fade.still`: with the fade on and nothing moving, no frame is drawn.
- `fade.bar`: the scroll bar shown over the faded top is drawn whole (not faded).
- `fade.edges.*` (T167, T176, T298, T539), in light and dark: in a unified window, a sidebar,
  which asks for nothing, has its scroll area's top on the content panel's top line and its
  bottom on the window's bottom edge (the fade touching it); its scroll bar's thumb, shown, starts 2 points below the
  panel's top line at the top and ends 2 points above the panel's bottom line at the end (the
  owner's "Lines -2", 2026-12-22: on the lines it looked as if it ran past the panel's rounded
  corners); its last row at the end rests on the panel's bottom line (8 points of content
  inset), and its first row (the first section's title) starts on the panel's top line (no
  content inset, the owner's "0"). `.drawn`: scrolled to its middle, its rows' text is drawn
  whole in the list's middle and nearly gone in the 3 points at each end, over a row's height
  of offsets. `.level`: with a `topInset` of 7 (the Tasks app's), the first row is 7 points
  further down, and the list's top and the thumb's ends stay where they were.
  `.in-list`, `.in-list-drawn`: a List that is a sidebar (`isInSidebar`, T691) ends as the
  Sidebar does; its first row keeps the List's own 3 points.
- `fade.edges.plain-list`: a List that is not a sidebar has its rows 3 points in from both its
  ends, and its thumb goes on to the list's own ends: nothing lies over those 3 points and no
  corner is rounded there (T2336; docs/scrolling.md, "The content inset").
- `fade.reveal`: in a sidebar, the keyboard moving the selection down and back up
  leaves the selected row clear of the full fade at both ends (the ends of the list excepted).
Linux, in the headless session (tests/lib/session.sh), at the session's scale; run it at scale 1
and at scale 2 (with SESS_RES=2600x2000: the window is 1200 by 900). Pictures: tests/results/fade/.
  python3 fade.py"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, pointer, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "fade")


def ease_in_out(t):
    """CSS's ease-in-out, cubic-bezier(0.42, 0, 0.58, 1)."""
    t = min(1.0, max(0.0, t))
    if t in (0.0, 1.0):
        return t
    bez = lambda u, a, b: 3 * (1 - u) ** 2 * u * a + 3 * (1 - u) * u * u * b + u ** 3
    lo, hi = 0.0, 1.0
    for _ in range(40):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if bez(mid, 0.42, 0.58) < t else (lo, mid)
    return bez((lo + hi) / 2, 0.0, 1.0)


def rule(hidden, viewport, cap=40.0, share=0.12, rest=4.0, reveal=96.0):
    """The fade's length at an end, in points (kit_core::scroll_fade::FadeEnd::length)."""
    full = min(cap, share * viewport) if share > 0 else cap
    rest = min(rest, full)
    t = min(1.0, max(0.0, hidden / reveal)) if reveal > 0 else 1.0
    return rest + (full - rest) * ease_in_out(t)


def lum(p):
    return 0.2126 * p[0] + 0.7152 * p[1] + 0.0722 * p[2]


def shot(a, fid, tag):
    p = os.path.join(SHOTS, f"{tag}.png")
    a.inspect.call("snapshot", path=p, id=fid)
    w, h, rows = C.read_png(p)
    return w, h, rows


def column(rows, x):
    return [lum(r[x]) for r in rows]


def ramp(values):
    """The run of samples from the start that are not fully black (lum above 2)."""
    n = 0
    for v in values:
        if v <= 2:
            break
        n += 1
    return n


def scroll_to(a, fid, y):
    a.inspect.call("scroll", id=fid, y=y)
    a.inspect.idle(5)
    time.sleep(0.15)


def ends(a, fid, tag, scale):
    """The fade's length at the top and at the bottom, in points, read down a column a quarter
    in from the left (away from the scroll bar)."""
    w, h, rows = shot(a, fid, tag)
    col = column(rows, w // 4)
    return ramp(col) / scale, ramp(col[::-1]) / scale, col


def lengths(a, scale):
    cases = [("fd-tall", 400.0, {}), ("fd-short", 250.0, {}),
             ("fd-custom", 400.0, {"end": dict(cap=24.0, rest=2.0, reveal=48.0)})]
    tol = 1.5 / scale
    for fid, vp, ov in cases:
        top_k, bot_k = ov.get("start", {}), ov.get("end", {})
        mx = 2000.0 - vp
        for y in (0.0, 48.0, 96.0, round(mx / 2), mx - 48.0, mx):
            scroll_to(a, fid, y)
            tag = f"{fid}.y{int(y)}"
            top, bottom, _ = ends(a, fid, tag, scale)
            want = (rule(y, vp, **top_k), rule(mx - y, vp, **bot_k))
            ok = abs(top - want[0]) <= tol and abs(bottom - want[1]) <= tol
            check(f"fade.length.{tag}", ok, {"drawn pt": [round(top, 2), round(bottom, 2)], "rule pt": [round(want[0], 2), round(want[1], 2)], "scale": scale})


def fixed(a, scale):
    tol = 1.5 / scale
    top, bottom, _ = ends(a, "fd-fits", "fd-fits", scale)
    check("fade.fits", abs(top - 4) <= tol and abs(bottom - 4) <= tol, {"drawn pt": [top, bottom], "rule pt": [4, 4]})

    scroll_to(a, "fd-zero", 0)
    w, h, rows = shot(a, "fd-zero", "fd-zero.y0")
    col = column(rows, w // 4)
    check("fade.zero", col[0] <= 2 and ramp(col) == 0, {"first rows' lum": [round(v) for v in col[:4]]})

    for y in (0.0, 900.0, 1800.0):
        scroll_to(a, "fd-inset", y)
        w, h, rows = shot(a, "fd-inset", f"fd-inset.y{int(y)}")
        col = column(rows, w // 4)
        inset = int(16 * scale)
        # Every row in the inset is the white page (the content fully clear) but the one that may
        # hold the edge of the ramp's start.
        clear = min(col[h - inset + 1:]) if inset > 1 else 255
        above = ramp(col[: h - inset][::-1]) / scale
        want = rule(1800.0 - y, 200.0 - 16.0)  # the share is of the length left inside the insets
        check(f"fade.inset.y{int(y)}", clear >= 253 and abs(above - want) <= tol,
              {"least lum in the inset": round(clear, 1), "fade above it pt": round(above, 2), "rule pt": round(want, 2)})

    scroll_to(a, "fd-plain", 800)
    top, bottom, _ = ends(a, "fd-plain", "fd-plain.y800", scale)
    check("fade.plain", top <= 1 / scale and bottom <= 1 / scale, {"drawn pt": [top, bottom]})

    w, h, rows = shot(a, "fd-x", "fd-x")
    line = [lum(p) for p in rows[h // 4]]
    start, end = ramp(line) / scale, ramp(line[::-1]) / scale
    want = (rule(0, 300), rule(1200, 300))
    check("fade.horizontal", abs(start - want[0]) <= tol and abs(end - want[1]) <= tol, {"drawn pt": [start, end], "rule pt": want})


def still(a):
    a.inspect.idle(5)
    time.sleep(1.2)  # past the scroll bar's hold and fade
    f0 = a.frame()
    time.sleep(1.0)
    f1 = a.frame()
    check("fade.still", f1 == f0, {"frames drawn in 1 s at rest": f1 - f0})


def bar(a, scale):
    """The scroll bar is drawn whole over the faded content. At offset 96 the top fade is 40 pt
    and the thumb (80 pt long) starts about 22 pt down, so it runs through the fade. The thumb is
    black at half opacity (light): over content of brightness c it draws about c / 2 whatever c
    is, so the share it darkens the content beside it, 1 - thumb / c, is the same at 24 pt (the
    content 60% faded) as at 36 pt (10% faded). Were the thumb faded with the content, that share
    would follow the content's opacity (0.4 against 0.9). The bar shows on the scroll, so the
    picture is taken at once."""
    a.inspect.call("scroll", id="fd-tall", y=0)
    a.inspect.idle(5)
    time.sleep(1.5)
    a.inspect.call("scroll", id="fd-tall", y=96)
    time.sleep(0.15)
    w, h, rows = shot(a, "fd-tall", "fd-tall.bar")
    xt, xc = w - int(6 * scale) - 1, w - int(20 * scale)

    def share(pt):
        ys = range(int(pt * scale), int((pt + 2) * scale))
        t = sum(lum(rows[y][xt]) for y in ys) / len(ys)
        c = sum(lum(rows[y][xc]) for y in ys) / len(ys)
        return 1 - t / c if c > 8 else None, round(t, 1), round(c, 1)

    near, far = share(24), share(34)
    ok = near[0] is not None and far[0] is not None and near[0] >= 0.3 and abs(near[0] - far[0]) <= 0.15
    check("fade.bar", ok, {"at 24 pt (share, thumb, content)": near, "at 34 pt": far})


def reveal(a, scale):
    tol = 1.0
    x, y = centre(a, "fd-sidebar-r0-2")
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.3)
    full = rule(1000, 420 - 2 * 0)  # the list's height is the pane's
    worst = []
    seen = 0
    for keyname, n in (("Down", 30), ("Up", 30)):
        for i in range(n):
            key(keyname)
            a.inspect.idle(5)
            t = a.tree()
            lst = find(t, "fd-sidebar-list")["bounds"]
            sel = [n_ for n_ in walk(t) if "selected" in (n_.get("states") or []) and str(n_.get("id") or "").startswith("fd-sidebar-r")]
            if not sel:
                continue
            seen += 1
            b = sel[0]["bounds"]
            above, below = b[1] - lst[1], (lst[1] + lst[3]) - (b[1] + b[3])
            sid = sel[0]["id"]
            at_end = sid in ("fd-sidebar-r0-0", "fd-sidebar-r5-7")
            # The fade's length is the list's: 12% of its height, up to 40.
            fl = rule(1000, lst[3])
            ok = at_end or (above >= fl - tol and below >= fl - tol)
            if not ok:
                worst.append({"row": sid, "above": round(above, 1), "below": round(below, 1), "fade": round(fl, 1)})
    check("fade.reveal", seen >= 50 and not worst, {"moves read": seen, "rows within the fade": worst[:4], "full fade pt": round(full, 1)})


def edges(a, scale):
    def box(t, i):
        b = find(t, i)["bounds"]
        return b[1], b[1] + b[3], b

    def thumb(fid, pane, y_from, y_to, tag, scroller=None):
        """The thumb's top and bottom in the window, in points: a picture with the bar shown
        against one after it has faded, at the same offset, in the pane's last 14 points."""
        scroller = scroller or f"{fid}-sidebar-list"
        scroll_to(a, scroller, y_from)
        a.inspect.call("scroll", id=scroller, y=y_to)
        time.sleep(0.15)
        w, h, on = shot(a, fid, f"{tag}.bar")
        time.sleep(2.2)
        a.inspect.idle(5)
        _, _, off = shot(a, fid, f"{tag}.nobar")
        xs = range(int((pane - 14) * scale), int(pane * scale))
        ys = [y for y in range(h) if any(abs(lum(on[y][x]) - lum(off[y][x])) > 12 for x in xs)]
        return (ys[0] / scale, (ys[-1] + 1) / scale) if ys else (None, None)

    def drawn(fid, lt, lb, tag, name):
        ends_, mid = [0.0, 0.0], 0.0
        for y in range(300, 328, 4):
            scroll_to(a, f"{fid}-sidebar-list", y)
            w, h, px = shot(a, fid, f"{fid}.{tag}.middle")
            xs, clear = range(int(20 * scale), int(100 * scale)), int(125 * scale)  # the labels, and a column past them
            ink = lambda y0, y1: max(abs(lum(px[yy][x]) - lum(px[yy][clear])) for yy in range(int(y0 * scale), int(y1 * scale)) for x in xs)
            ends_ = [max(ends_[0], ink(lt, lt + 3)), max(ends_[1], ink(lb - 3, lb))]
            mid = max(mid, ink(lt + 100, lt + 160))
        check(name, mid > 100 and max(ends_) <= 0.2 * mid, {"text's contrast at the top, at the bottom": [round(e, 1) for e in ends_], "in the middle": round(mid, 1)})

    tol = 0.25
    bar_inset, top_inset = 2.0, 0.0  # sidebar-ends.ts, BAR_INSET, and sidebar.tsx, TOP_INSET (T298)
    for dark in (False, True):
        tag = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        a.inspect.idle(5)
        time.sleep(0.3)
        t = a.tree()
        wy0, wy1, wb = box(t, "fd-win")
        ly0, ly1, _ = box(t, "fd-win-sidebar-list")
        py0, py1, _ = box(t, "fd-win-panel")
        rel = lambda *v: [round(x - wy0, 2) for x in v]
        top, bottom = py0 - wy0, py1 - wy0
        check(f"fade.edges.{tag}.list", abs(ly0 - py0) <= tol and abs(ly1 - wy1) <= tol,
              {"list top, bottom": rel(ly0, ly1), "panel top, bottom": rel(py0, py1), "window bottom": rel(wy1)})
        t0, _ = thumb("fd-win", 150, 300, 0, f"fd-win.{tag}.top")
        _, t1 = thumb("fd-win", 150, 0, 100000, f"fd-win.{tag}.end")
        ok = t0 is not None and t1 is not None and abs(t0 - (top + bar_inset)) <= tol and abs(t1 - (bottom - bar_inset)) <= tol
        check(f"fade.edges.{tag}.bar", ok, {"thumb top at the top, bottom at the end": [t0, t1], "panel": [top, bottom],
                                            "want": [top + bar_inset, bottom - bar_inset]})
        # At the end, the last row rests on the panel's bottom line (the content inset).
        t = a.tree()
        rows = sorted((n_["bounds"][1] + n_["bounds"][3]) for n_ in walk(t) if n_.get("role") == "treeitem" and str(n_.get("id") or "").startswith("fd-win-sidebar-"))
        last = round(rows[-1] - wy0, 2) if rows else None
        check(f"fade.edges.{tag}.last-row", last is not None and abs(last - bottom) <= tol, {"last row's bottom at the end": last, "panel bottom": bottom})
        # The first item row at rest, under its section's title (one row of 28).
        rh, level = 28.0, 7.0
        scroll_to(a, "fd-win-sidebar-list", 0)
        scroll_to(a, "fd-win-level-sidebar-list", 0)
        t = a.tree()
        first = lambda p, oy: round(sorted(n_["bounds"][1] for n_ in walk(t) if n_.get("role") == "treeitem" and str(n_.get("id") or "").startswith(p))[0] - oy, 2)
        row = first("fd-win-sidebar-", wy0)
        check(f"fade.edges.{tag}.first-row", abs(row - (top + top_inset + rh)) <= 0.01, {"first row": row, "want": top + top_inset + rh})
        # The rows fade: the text's strongest contrast over a row's height of offsets, in the
        # list's middle and in the 3 points at each end (the full fade is 12% of 262: 31).
        drawn("fd-win", ly0 - wy0, ly1 - wy0, tag, f"fade.edges.{tag}.drawn")
        # A first row level with another list's: only the rows move.
        vy0, _, _ = box(t, "fd-win-level")
        vl0, vl1, _ = box(t, "fd-win-level-sidebar-list")
        at = first("fd-win-level-sidebar-", vy0)
        u0, _ = thumb("fd-win-level", 150, 300, 0, f"fd-win-level.{tag}.top")
        _, u1 = thumb("fd-win-level", 150, 0, 100000, f"fd-win-level.{tag}.end")
        ok = abs(at - (row + level)) <= 0.01 and abs(vl0 - vy0 - (ly0 - wy0)) <= tol and abs(vl1 - vy0 - (ly1 - wy0)) <= tol
        ok = ok and u0 is not None and u1 is not None and abs(u0 - (top + bar_inset)) <= tol and abs(u1 - (bottom - bar_inset)) <= tol
        check(f"fade.edges.{tag}.level", ok, {"first row": at, "want": row + level, "list top, bottom": [round(vl0 - vy0, 2), round(vl1 - vy0, 2)],
                                              "thumb top at the top, bottom at the end": [u0, u1]})
        # `in-list`: a List that is a sidebar (isInSidebar, T691) ends as the Sidebar does: the last row on the
        # panel's bottom line, the bar inside the panel's lines, the rows fading. Its first row
        # keeps the List's own 3 points.
        x0, _, _ = box(t, "fd-win-list")
        el0, el1, _ = box(t, "fd-win-list-sidebar-list")
        v0, _ = thumb("fd-win-list", 150, 300, 0, f"fd-win-list.{tag}.top")
        opts = lambda: sorted((n_["bounds"][1] - x0, n_["bounds"][1] + n_["bounds"][3] - x0) for n_ in walk(a.tree()) if n_.get("role") == "option" and str(n_.get("id") or "").startswith("fd-win-list-sidebar-"))
        scroll_to(a, "fd-win-list-sidebar-list", 0)
        lead = opts()[0][0]
        _, v1 = thumb("fd-win-list", 150, 0, 100000, f"fd-win-list.{tag}.end")
        last = opts()[-1][1]
        ok = abs(el0 - x0 - top) <= tol and abs(el1 - x0 - (wy1 - wy0)) <= tol and abs(lead - (top + 3)) <= tol and abs(last - bottom) <= tol
        ok = ok and v0 is not None and v1 is not None and abs(v0 - (top + bar_inset)) <= tol and abs(v1 - (bottom - bar_inset)) <= tol
        check(f"fade.edges.{tag}.in-list", ok, {"list top, bottom": [round(el0 - x0, 2), round(el1 - x0, 2)], "first row's top": round(lead, 2), "last row's bottom at the end": round(last, 2),
                                                "panel": [top, bottom], "thumb top at the top, bottom at the end": [v0, v1]})
        drawn("fd-win-list", el0 - x0, el1 - x0, tag, f"fade.edges.{tag}.in-list-drawn")
    a.inspect.call("appearance", dark=None)
    a.inspect.idle(5)
    # A List that is not a sidebar: its rows 3 points in from both its ends, and the bar reaching
    # the list's ends, past them (docs/scrolling.md, "The content inset").
    b0, b1, _ = box(a.tree(), "fd-list")
    rows = lambda: sorted((n_["bounds"][1] - b0, n_["bounds"][1] + n_["bounds"][3] - b0) for n_ in walk(a.tree()) if n_.get("role") == "option" and str(n_.get("id") or "").startswith("fd-list-rows-"))
    p0, _ = thumb("fd-list", 120, 300, 0, "fd-list.top", "fd-list-rows-list")
    lead = rows()[0][0]
    _, p1 = thumb("fd-list", 120, 0, 100000, "fd-list.end", "fd-list-rows-list")
    last = rows()[-1][1]
    ok = abs(lead - 3) <= tol and abs(last - (b1 - b0 - 3)) <= tol and p0 is not None and p1 is not None and abs(p0) <= tol and abs(p1 - (b1 - b0)) <= tol
    check("fade.edges.plain-list", ok, {"first row's top, last row's bottom": [round(lead, 2), round(last, 2)], "thumb top at the top, bottom at the end": [p0, p1], "list": round(b1 - b0, 2)})


def walk(n):
    yield n
    for c in n.get("children", []) or []:
        yield from walk(c)


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "fade.mjs"), size="1200x900")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        w, _, _ = shot(a, "fd-tall", "fd-tall.first")
        scale = round(w / find(a.tree(), "fd-tall")["bounds"][2], 3)
        lengths(a, scale)
        fixed(a, scale)
        still(a)
        bar(a, scale)
        reveal(a, scale)
        edges(a, scale)
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
