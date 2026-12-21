"""One scrolling behavior for every scrolling view (kit/docs/scrolling.md, "One behavior, one way
or both"; T220), headless, through crates/backend-rune/examples/scroll_trace.rs.

The owner, 2026-12-21: "I want the same behavior, the same values, and the same behavior between
normal scroll views and dual axis scroll views." A view that pans both ways is a view that
scrolls one way with a second axis: the same finger events moving only along one axis must draw
the same offsets on that axis, frame by frame, whatever the view.

- scroll.same.<gesture>: each gesture runs over a list that scrolls one way (600 points tall over
  28,000), over a view that scrolls both ways and pans freely (600 by 600 over 4,000 by 28,000,
  the canvas's stage), and over one that scrolls both ways locked to an axis, and the vertical
  offsets of the three must agree within 0.01 pt at every frame. The gestures: AppKit's
  scripted ones (tests/data/scroll: drags, a pull past the top, a regrab during the return, a
  glide into the top), the edge gestures of the two-way view turned onto the vertical axis
  (tests/data/scroll-edges: a pull, a turn back, a catch during the return, a flick back out of a
  stretch), three of the owner's real flicks (tests/data/scroll/native-flicks.json: the slowest,
  the median and the fastest; the median again after fingers rested 40 ms), a touch that catches
  a glide, and a second flick during a glide.
- pan.fits.*: content that fits, the macOS rule (AppKit's default elasticity: vertical allowed,
  horizontal automatic). A two-way view whose content is smaller than the view on both axes
  stretches vertically when pulled and never moves horizontally; content wider than the view
  but shorter stretches both ways.
"""
import json
import os
import subprocess
import tempfile

from verdicts import known_or_check

# The checks that fail with a renderer whose pin does not carry
# kit/patches/rune/proposed/one-scroll-path.patch (T220): they print KNOWN until it does, then
# FIXED, and these marks go.
PATCH = "T220: the renderer patch one-scroll-path.patch is not on the pin yet"
KNOWN = {"glide-into-top", "edge-catch", "edge-flick-in", "flick-slow", "flick-median", "flick-fast",
         "flick-median-rested", "glide-second-flick", "pan.fits.small", "pan.fits.small-flick"}

FPS = 120
LEAD = 0.1  # scroll_trace posts the first event 0.1 s into its trace
TOLERANCE = 0.01

# The view and content of the three layouts: the same length on the vertical axis.
ONE_WAY = {}  # scroll_trace's list: 500 x 600 over 28,000 points of rows
FREE = {"layout": "both", "panning": "free", "view": [600, 600], "content": [4000, 28000]}
LOCKED = {"layout": "both", "panning": "locked", "view": [600, 600], "content": [4000, 28000]}


def trace(tool, fx):
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(fx, f)
    try:
        r = subprocess.run([tool, f.name, str(FPS)], capture_output=True, text=True, timeout=120)
    finally:
        os.unlink(f.name)
    return json.loads(r.stdout)["samples"]


def vertical(tool, layout, start, events):
    """The vertical offsets drawn for `events` (finger deltas along y only) over `layout`."""
    fx = dict(layout, name="same", events=events)
    fx["start"] = [0, start] if layout else start
    return [(s[0] - LEAD, s[-1]) for s in trace(tool, fx)]


def onto_y(events):
    """A gesture's horizontal deltas made vertical, its vertical ones dropped: the edge gestures
    of the two-way view, pulled along x, as a pull along a list's one axis."""
    return [dict(e, dx=0, dy=e.get("dx", 0)) for e in events]


def only_y(events):
    return [dict(e, dx=0) for e in events]


def shifted(events, by):
    return [dict(e, t=round(e["t"] + by, 4)) for e in events]


def gestures(kit):
    """name: (start offset, events), all moving along y only."""
    data = os.path.join(kit, "tests", "data")
    out = {}
    for name in ("slow-drag", "fast-drag", "tiny", "drag-past-top", "regrab-bounce", "glide-into-top"):
        fx = json.load(open(os.path.join(data, "scroll", f"{name}.json")))
        out[name] = (fx["start"], only_y(fx["events"]))
    for name in ("free-edge-pull", "free-edge-reverse", "free-edge-catch", "free-edge-flick-in"):
        fx = json.load(open(os.path.join(data, "scroll-edges", f"{name}.json")))
        # Pulled past the start edge along x from 0: the same pull past the top of a list.
        out[name.replace("free-", "")] = (fx["start"][0], onto_y(fx["events"]))
    flicks = json.load(open(os.path.join(data, "scroll", "native-flicks.json")))
    by_speed = sorted(flicks["flicks"], key=lambda f: f["native"]["v0"])
    start = flicks["start"]
    for label, f in (("flick-slow", by_speed[0]), ("flick-median", by_speed[len(by_speed) // 2]), ("flick-fast", by_speed[-1])):
        out[label] = (start, only_y(f["events"]))
    # The median flick by fingers that rested on the trackpad 40 ms first (a may-begin event, then
    # the first movement's began): the speed is measured from the movement's began in both.
    med = by_speed[len(by_speed) // 2]["events"]
    out["flick-median-rested"] = (start, [{"t": 0.0, "dx": 0, "dy": 0, "phase": 128, "momentum": 0}] + shifted(only_y(med), 0.04))
    a, b = by_speed[len(by_speed) // 2], by_speed[-2]
    lift = a["lift"]
    # Fingers touch 0.25 s into the glide, rest 0.2 s and lift without moving.
    catch = only_y(a["events"]) + [
        {"t": round(lift + 0.25, 4), "dx": 0, "dy": 0, "phase": 128, "momentum": 0},
        {"t": round(lift + 0.45, 4), "dx": 0, "dy": 0, "phase": 4, "momentum": 0},
    ]
    out["glide-catch"] = (start, catch)
    # A second flick, the same way, 0.2 s into the first one's glide.
    out["glide-second-flick"] = (start, only_y(a["events"]) + shifted(only_y(b["events"]), lift + 0.2))
    return out


def run(check, tool, kit):
    if not os.path.exists(tool):
        check("scroll-same", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    for name, (start, events) in gestures(kit).items():
        one = vertical(tool, ONE_WAY, start, events)
        seen = {"one_way_end": round(one[-1][1], 2)}
        worst = 0.0
        for label, layout in (("free", FREE), ("locked", LOCKED)):
            other = vertical(tool, layout, start, events)
            diffs = [(abs(a[1] - b[1]), a[0]) for a, b in zip(one, other)]
            d, t = max(diffs) if diffs else (99.0, None)
            worst = max(worst, d)
            seen[f"{label}_end"] = round(other[-1][1], 2)
            seen[f"{label}_worst"] = round(d, 3)
            seen[f"{label}_worst_at_s"] = None if t is None else round(t, 3)
            if len(one) != len(other):
                worst = 99.0
        known_or_check(f"scroll.same.{name}", worst <= TOLERANCE, seen, PATCH if name in KNOWN else None)
    fits(check, tool)


def fits(check, tool):
    """pan.fits.*: a two-way view panning freely, its content smaller than the view."""
    pull = [{"t": 0.0, "dx": 0, "dy": 0, "phase": 128, "momentum": 0},
            {"t": 0.0083, "dx": 2, "dy": 2, "phase": 1, "momentum": 0}]
    pull += [{"t": round(0.0083 * (i + 2), 4), "dx": 4, "dy": 4, "phase": 2, "momentum": 0} for i in range(37)]
    lift = round(0.0083 * 39 + 0.3, 4)  # held still for 0.3 s, then lifted
    pull += [{"t": lift, "dx": 0, "dy": 0, "phase": 4, "momentum": 0}]
    # A flick to the right, lifted while moving.
    flick = [{"t": 0.0, "dx": 0, "dy": 0, "phase": 128, "momentum": 0},
             {"t": 0.0083, "dx": 3, "dy": 0, "phase": 1, "momentum": 0}]
    flick += [{"t": round(0.0083 * (i + 2), 4), "dx": 12, "dy": 0, "phase": 2, "momentum": 0} for i in range(10)]
    flick += [{"t": round(0.0083 * 12, 4), "dx": 0, "dy": 0, "phase": 4, "momentum": 0}]
    base = {"name": "fits", "layout": "both", "panning": "free", "view": [600, 500], "start": [0, 0]}

    s = trace(tool, dict(base, content=[400, 300], events=pull))
    xs, ys = [v[1] for v in s], [v[2] for v in s]
    deepest = round(min(ys), 2)
    ok = max(abs(x) for x in xs) <= 1e-6 and deepest < -5 and abs(ys[-1]) <= 0.5
    known_or_check("pan.fits.small", ok, {"x_moved_most": round(max(abs(x) for x in xs), 3), "y_deepest": deepest,
                                 "end": [round(xs[-1], 2), round(ys[-1], 2)]}, PATCH)

    s = trace(tool, dict(base, content=[400, 300], events=flick))
    xs = [v[1] for v in s]
    known_or_check("pan.fits.small-flick", max(abs(x) for x in xs) <= 1e-6,
                   {"x_moved_most": round(max(abs(x) for x in xs), 3)}, PATCH)

    s = trace(tool, dict(base, content=[1000, 300], events=pull))
    xs, ys = [v[1] for v in s], [v[2] for v in s]
    dx, dy = round(min(xs), 2), round(min(ys), 2)
    ok = dx < -5 and dy < -5 and abs(xs[-1]) <= 0.5 and abs(ys[-1]) <= 0.5
    check("pan.fits.wide", ok, {"x_deepest": dx, "y_deepest": dy, "end": [round(xs[-1], 2), round(ys[-1], 2)]})
