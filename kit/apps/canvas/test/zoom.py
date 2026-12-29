"""A zoomed page scrolls all the way to its edges (T674). The owner, on 2026-12-23: "zooming in a
canvas doesn't let me then scroll to the edges."

The canvas in dev mode in a window of the owner's size (pan.py's), driven with real input: the
toolbar's zoom buttons are clicked, Control is held with the wheel, and two fingers swipe over the
page. For each kind of page the stage shows, one with a fixed size, one sized to its content (a
large one, then a small one) and one that fills the stage:

- at 200%, and at 400% for the first two, swipes toward each corner, until the page stops, bring
  each of its four edges into the stage, with the stage's padding where the page has one;
- Control with the wheel keeps the page's point under the pointer where it is, in and out, as far
  as the page's edges allow; the toolbar's zoom keeps the stage's center in every frame it is seen;
- a swipe while the zoom still glides (seen gliding as the swipe starts), and one as soon as it has
  ended, moves the page and is not undone (from the page's end, zooming out: the zoom's own offset
  is then past the new end). Not on the small page, which has nowhere to go at 200%;
- at 50% the page takes the room it is drawn in; back at 100% it is where it was.

And once each: the mouse wheel reaches the ends too, and an entry sized to its content that is
opened in a stage already zoomed reaches its edges.

Where things are is read from the inspect tree, as drawn. Run inside a headless session
(tests/lib/session.sh), from kit/:

    python3 apps/canvas/test/zoom.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, math, subprocess, sys, time

from pan import SMALL, Canvas, check, failures, walk
from kitapp import pointer

FIT = "Foundations/Icons/Icon twins"
# Each kind of page: its name here, its entry, the stage's padding around it (p-8 for a fixed size).
PAGES = [("fixed", "Foundations/Color/Colors", 32), ("fit", FIT, 0), ("fit-small", SMALL, 0), ("free", "Foundations/Color/Text colors", 0)]
FAR = 400  # a move of a swipe that goes to an end, in points; 10 moves a swipe
NEAR = 20  # a move of a swipe whose distance is checked
CLOSE = 1.0


def view(c):
    """The stage's box, the page's box as drawn, and the zoom the toolbar shows."""
    ns = c.nodes()
    shown = c.node("scale", ns)
    label = next((n.get("label") for n in walk(shown.get("children") or []) if n.get("role") == "text"), None) if shown else None
    return {"stage": c.node("canvas-stage", ns)["bounds"], "page": c.node("canvas-frame", ns)["bounds"], "zoom": label}


def still(c, seconds=10):
    """Reads the view until three reads in a row, 80 ms apart, are the same."""
    end, last, same = time.time() + seconds, None, 0
    while time.time() < end:
        try:
            v = view(c)
        except (TypeError, RuntimeError):
            v = None  # between two pages
        same = same + 1 if v is not None and v == last else 0
        if same >= 2:
            return v
        last = v
        time.sleep(0.08)
    raise RuntimeError(f"the page did not come to rest in {seconds} s: {last}")


def click(c, id):
    b = c.node(id)["bounds"]
    x, y = c.screen(b, b[2] / 2, b[3] / 2)
    pointer("move", x, y)
    pointer("click")


def middle(c, v):
    x, y = c.screen(v["stage"], v["stage"][2] / 2, v["stage"][3] / 2)
    pointer("move", x + 1, y)
    pointer("move", x, y)


def show(c, entry):
    """Opens an entry and waits for the window to show it (its row is selected in the same frame)."""
    c.open(entry, "canvas-frame")
    end = time.time() + 10
    while time.time() < end:
        if any(n.get("label") == entry and "selected" in (n.get("states") or []) for n in c.nodes()):
            return still(c)
    raise RuntimeError(f"{entry} is not shown")


def zoom_to(c, percent):
    """Clicks the toolbar's zoom buttons until it shows `percent`, and waits for the page to rest."""
    for _ in range(8):
        now = int(still(c)["zoom"].rstrip("%"))
        if now == percent:
            return still(c)
        click(c, "zoom-in" if now < percent else "zoom-out")
        until(c, lambda v: v["zoom"] != f"{now}%")
    raise RuntimeError(f"the zoom did not reach {percent}%")


def until(c, wanted, seconds=5):
    end = time.time() + seconds
    while time.time() < end:
        v = view(c)
        if wanted(v):
            return v
    raise RuntimeError(f"not seen in {seconds} s: {v}")


def to_end(c, dx, dy, move="swipe2"):
    """Swipes (or turns the wheel) until the page stops, the pointer in the middle of the stage."""
    v = still(c)
    middle(c, v)
    for _ in range(20):
        if move == "swipe2":
            pointer("swipe2", dx, dy, 10, 16, 100)
            time.sleep(0.3)  # the swipe itself: the reads below start as it ends
        else:
            pointer("scroll" if dy else "hscroll", dy or dx)
            time.sleep(0.05)
        now = still(c)
        if now["page"] == v["page"]:
            return now
        v = now
    raise RuntimeError(f"the page still moves after 20 swipes: {v}")


def edge(v, side, pad):
    """How far inside the stage (its padding taken off) the page's edge is: negative, cut off."""
    (sx, sy, sw, sh), (x, y, w, h) = v["stage"], v["page"]
    return round({"left": x - sx, "top": y - sy, "right": sx + sw - x - w, "bottom": sy + sh - y - h}[side] - pad, 1)


def edges(c, name, pad, magnified):
    """Swipes toward two corners and checks the edges there. `magnified`: the size at this zoom."""
    v = still(c)
    size = v["page"][2:]
    check(f"{name}.size", all(abs(a - b) <= CLOSE for a, b in zip(size, magnified)), {"drawn": size, "expected": magnified, "stage": v["stage"][2:]})
    for sides, by in ((("left", "top"), -FAR), (("right", "bottom"), FAR)):
        v = to_end(c, by, by)
        for axis, side in enumerate(sides):
            overflows = v["page"][2 + axis] + 2 * pad > v["stage"][2 + axis]
            gap = edge(v, side, pad)
            # An edge of a page larger than the stage stops at the stage's; a smaller page is whole.
            check(f"{name}.{side}", gap >= -CLOSE and (gap <= CLOSE or not overflows), {"inside_by": gap, "larger_than_stage": overflows, "page": v["page"], "stage": v["stage"]})


def placed(v, at, x, y, pad):
    """Where the page's corner should be for its point `at` (parts of the page) to be at (x, y).
    A page that would show past its own edge stops at the edge instead, and the point moves by the
    rest. Only for a page larger than the stage."""
    out = []
    for i, p in enumerate((x, y)):
        size, start, room = v["page"][2 + i], v["stage"][i], v["stage"][2 + i]
        out.append(min(start + pad, max(start + room - pad - size, p - at[i] * size)))
    return out


def held(c, name, clicks, pad):
    """Control with the wheel at a point away from the stage's middle: the page's point stays."""
    v = still(c)
    (sx, sy, sw, sh), p = v["stage"], v["page"]
    x, y = c.screen(v["stage"], round(sw * 0.35), round(sh * 0.4))
    o = c.screen([0, 0], 0, 0)
    px, py = x - o[0], y - o[1]
    at = [(px - p[0]) / p[2], (py - p[1]) / p[3]]  # the point, as parts of the page
    pointer("move", x + 1, y)
    pointer("move", x, y)
    keys = subprocess.Popen(["wtype", "-M", "ctrl", "-s", "500", "-m", "ctrl"])
    time.sleep(0.2)  # Control reaches the window before the wheel does (tests/lib/driving.py, modclick)
    pointer("scroll", 15 * clicks)
    keys.wait(timeout=5)
    now = still(c)
    q, want = now["page"], placed(now, at, px, py, pad)
    off = [round(q[i] - want[i], 1) for i in (0, 1)]
    stopped = [round(want[0] + at[0] * q[2] - px, 1), round(want[1] + at[1] * q[3] - py, 1)]
    check(name, now["zoom"] != v["zoom"] and max(map(abs, off)) <= 1.5, {"off_by": off, "moved_by_the_edge": stopped, "zoom": [v["zoom"], now["zoom"]], "page": q, "stage": now["stage"]})


def glides(c, name, pad, width):
    """The toolbar's zoom from 200% to 400%: the stage's center stays in every frame that is seen."""
    v = zoom_to(c, 200)
    (sx, sy, sw, sh), p = v["stage"], v["page"]
    x, y = sx + sw / 2, sy + sh / 2
    at = [(x - p[0]) / p[2], (y - p[1]) / p[3]]
    click(c, "zoom-in")
    seen, worst, end = set(), 0, time.time() + 5
    while time.time() < end:
        now = view(c)
        q = now["page"]
        seen.add(round(q[2]))
        worst = max(worst, abs(q[0] + at[0] * q[2] - x), abs(q[1] + at[1] * q[3] - y))
        if abs(q[2] - 4 * width) <= CLOSE:
            break
    still(c)
    check(name, worst <= 2 and len(seen) > 2, {"center_moved_by_at_most": round(worst, 1), "widths_seen": sorted(seen)})


def kept(c, name, pad, width, is_during):
    """From the page's end at 400%, zoomed out to 200% and swiped back at once."""
    for _ in range(5):
        zoom_to(c, 400)
        to_end(c, FAR, FAR)
        click(c, "zoom-out")
        if not is_during:
            until(c, lambda v: abs(v["page"][2] - 2 * width) <= CLOSE)
        else:
            # The read may come before the glide's first frame.
            until(c, lambda v: v["page"][2] < 4 * width - CLOSE)
        x, y = c.screen(c.node("canvas-stage")["bounds"], 600, 400)
        pointer("move", x, y)
        starts_at = round(view(c)["page"][2] / width * 100)
        pointer("swipe2", -NEAR, -NEAR, 10, 16, 300)
        time.sleep(0.5)  # the swipe itself
        v = still(c)
        if not is_during or 201 < starts_at < 399:
            break
    else:
        return check(name, False, "no swipe started while the zoom was seen gliding, in 5 tries")
    size = [n + 2 * pad for n in v["page"][2:]]
    room = [max(0, size[i] - v["stage"][2 + i]) for i in (0, 1)]
    back = [max(0, round(-edge(v, side, pad), 1)) for side in ("right", "bottom")]
    sent = NEAR * 10
    least = [min(r, sent * 0.95) for r in room]
    check(name, all(b >= n - CLOSE for b, n in zip(back, least)), {"back_from_end": back, "sent": sent, "room": room, "at_least": least, "starts_at_percent": starts_at, "zoom": v["zoom"]})


def page(c, name, entry, pad):
    show(c, entry)
    first = zoom_to(c, 100)
    w, h = first["page"][2:]
    print(f"INFO zoom.{name}: {entry} at 100% " + json.dumps(first), flush=True)
    # A page that fills the stage is magnified from the stage's size in whole points (use-stage.ts,
    # Math.round), so a stage of 1310.5 points makes a page of 1311 of them, 5244 at 400%.
    if name == "free":
        w, h = math.floor(w + 0.5), math.floor(h + 0.5)
    # One zoom is enough for the small page and the one that fills the stage: at 400% the one is
    # placed as the large page is, and the other as the page with a fixed size is, but for its padding.
    for percent in (200, 400) if name in ("fixed", "fit") else (200,):
        zoom_to(c, percent)
        edges(c, f"zoom.{name}-{percent}", pad, [w * percent / 100, h * percent / 100])
    if name in ("fixed", "fit"):
        kept(c, f"zoom.{name}-swipe-after-zoom", pad, w, False)
        glides(c, f"zoom.{name}-center-stays-in-glide", pad, w)
    if name != "fit-small":
        kept(c, f"zoom.{name}-swipe-during-zoom", pad, w, True)
        middle(c, still(c))
        pointer("swipe2", -60, -60, 10, 16, 100)
        time.sleep(0.3)  # the swipe itself
        held(c, f"zoom.{name}-point-stays-in", -1, pad)
        held(c, f"zoom.{name}-point-stays-out", 1, pad)
    if name in ("fixed", "fit-small"):
        v = zoom_to(c, 50)
        to_end(c, -FAR, -FAR)
        v = still(c)
        center = (v["page"][0] + v["page"][2] / 2) - (v["stage"][0] + v["stage"][2] / 2)
        is_placed = abs(center) <= CLOSE if name == "fit-small" else abs(edge(v, "left", pad)) <= CLOSE
        check(f"zoom.{name}-50-placed", is_placed and abs(edge(v, "top", pad)) <= CLOSE, v)
    v = zoom_to(c, 100)
    to_end(c, -FAR, -FAR)
    v = still(c)
    check(f"zoom.{name}-back-at-100", all(abs(a - b) <= CLOSE for a, b in zip(v["page"], first["page"])), {"page": v["page"], "at_first": first["page"]})
    return w, h


def main():
    began = time.time()
    c = Canvas()
    sizes = {}
    try:
        for name, entry, pad in PAGES:
            try:
                sizes[name] = page(c, name, entry, pad)
            except (RuntimeError, TypeError, subprocess.TimeoutExpired) as e:
                check(f"zoom.{name}-ran", False, f"{type(e).__name__}: {e}")
        # The mouse wheel reaches the ends of a zoomed page.
        show(c, PAGES[0][1])
        zoom_to(c, 200)
        to_end(c, 0, 600, "wheel")
        v = to_end(c, 600, 0, "wheel")
        gaps = [edge(v, "right", 32), edge(v, "bottom", 32)]
        check("zoom.wheel-to-end", max(map(abs, gaps)) <= CLOSE, {"inside_by": gaps, "page": v["page"], "stage": v["stage"]})
        # The small entry, then the large one opened with the stage at 200% already.
        show(c, SMALL)
        zoom_to(c, 200)
        show(c, FIT)
        w, h = sizes.get("fit", (0, 0))
        edges(c, "zoom.opened-at-200", 0, [w * 2, h * 2])
    finally:
        c.stop()
    print(f"INFO zoom: {time.time() - began:.0f} s", flush=True)
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
