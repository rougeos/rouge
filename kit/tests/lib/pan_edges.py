"""The edges of a view that pans freely both ways (kit/docs/scrolling.md, "Both ways: at the
edges"; T220), headless: each fixture in tests/data/scroll-edges holds a two-finger gesture as
AppKit's scroll view received it over a 4,000 x 4,000 grid in 600 x 500 points with
predominant-axis scrolling off, and what it drew. The same events go through our physics
(crates/backend-rune/examples/scroll_trace.rs, its two-way grid, panning free).

- pan.edge.pull: fingers pull 240 pt past the left edge while moving 160 pt down the grid, rest,
  lift. x stretches past its edge as AppKit's (its deepest within 1.5 pt of AppKit's) while y
  follows the fingers exactly at every frame; after the lift x comes back to its edge and rests
  there, never beyond it.
- pan.corner.pull: the same pull past a corner: both axes stretch as AppKit's and come back.
- pan.edge.reverse: fingers pull past the left edge and turn back without lifting: the stretch
  shrinks as soon as they turn (no travel kept beyond the edge: AppKit's stretch and ours stay
  within 2.5 pt at every frame, AppKit's drawing lag allowed for), and the grid then follows the
  fingers exactly into the content and rests where they stop, as AppKit's.
- pan.edge.catch: a pull past the edge, lifted, and fingers that touch again during the return:
  the stretch holds where they caught it while they rest, and returns when they lift.
- pan.edge.flick-in, pan.corner.flick-in: fingers pulled past the edge flick back towards the
  content and lift while still past it (scripted events, the ones posted to AppKit; what AppKit
  received was coalesced by the system and no longer lifts past the edge): the grid crosses its
  edge within 0.1 s and glides on into the content (at least 150 pt), as AppKit's does (1,094 and
  733 pt there; AppKit's own glide from scripted events is not ours to match,
  kit/docs/scrolling.md). The return alone (what the renderer did before) stopped 55 to 71 pt
  past the edge.
"""
import glob
import json
import os
import subprocess
import tempfile

LEAD = 0.1  # scroll_trace posts the first event 0.1 s into its trace
FPS = 120
# Until the renderer's pin carries the change (kit/patches/rune/proposed/free-pan-edges.patch),
# these checks print KNOWN rather than fail; once they pass they print FIXED: remove this mark.
KNOWN = "T220: needs the renderer change kit/patches/rune/proposed/free-pan-edges.patch"


def trace(tool, fx):
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(fx, f)
    try:
        r = subprocess.run([tool, f.name, str(FPS)], capture_output=True, text=True, timeout=120)
    finally:
        os.unlink(f.name)
    return [[v[0] - LEAD, v[1], v[2]] for v in json.loads(r.stdout)["samples"]]


def phases(fx, codes):
    return [e["t"] for e in fx["events"] if e["phase"] in codes and not e.get("momentum")]


def fingers(fx, t):
    """Where the fingers have taken the grid by time `t` (offsets: the content follows them)."""
    due = [e for e in fx["events"] if not e.get("momentum") and e["t"] <= t + 1e-9]
    return [fx["start"][0] - sum(e["dx"] for e in due), fx["start"][1] - sum(e["dy"] for e in due)]


def at(s, t):
    return next((v for v in s if v[0] >= t), s[-1])


def stretch_against(s, ak, axis, t0, t1):
    """The worst difference between AppKit's stretch past the start edge on `axis` (its frames in
    [t0, t1]) and ours, AppKit's drawing lag allowed for (the best of 0 to 40 ms), and AppKit's
    whole points (ours floored towards zero as AppKit draws)."""
    best = None
    for lag in (0.0, 0.01, 0.02, 0.03, 0.04):
        worst = 0.0
        for f in ak:
            if not t0 <= f[0] <= t1:
                continue
            o = min(0.0, float(int(at(s, f[0] - lag)[1 + axis])))  # towards zero
            worst = max(worst, abs(o - min(0, f[1 + axis])))
        best = worst if best is None else min(best, worst)
    return round(best or 0.0, 2)


def run(check, known_or_check, tool, kit):
    if not os.path.exists(tool):
        check("pan-edges", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    fxs = {os.path.basename(p)[:-5]: json.load(open(p)) for p in sorted(glob.glob(os.path.join(kit, "tests", "data", "scroll-edges", "*.json")))}
    verdict = lambda name, ok, seen: known_or_check(name, ok, seen, KNOWN)

    for name, axes in (("free-edge-pull", (0,)), ("free-corner-pull", (0, 1))):
        fx = fxs[name]
        s, ak = trace(tool, fx), fx["appkit"]
        lift = phases(fx, (4, 8))[-1]
        held = [v for v in s if v[0] <= lift]
        deep_ours = [round(min(v[1 + a] for v in s), 2) for a in axes]
        deep_ak = [min(f[1 + a] for f in ak) for a in axes]
        free_axes = [a for a in (0, 1) if a not in axes]
        # The axis in range follows the fingers at every frame (the trace feeds every event due
        # by a frame before drawing it).
        off = max([abs(v[1 + a] - fingers(fx, v[0])[a]) for v in held for a in free_axes] or [0.0])
        after = [v for v in s if v[0] > lift]
        end = s[-1][1:]
        beyond = max([v[1 + a] for v in after for a in axes] or [0.0])
        ok = (all(d < -5 for d in deep_ours) and all(abs(o - k) <= 1.5 for o, k in zip(deep_ours, deep_ak))
              and off <= 0.5 and all(abs(end[a]) <= 0.5 for a in axes) and beyond <= 0.5
              and all(abs(end[a] - ak[-1][1 + a]) <= 1 for a in free_axes))
        verdict("pan.edge.pull" if name == "free-edge-pull" else "pan.corner.pull", ok,
                {"deepest_ours": deep_ours, "deepest_appkit": deep_ak, "in_range_off_fingers": round(off, 2),
                 "end": [round(v, 2) for v in end], "appkit_end": ak[-1][1:], "beyond_edge_after_lift": round(beyond, 2)})

    fx = fxs["free-edge-reverse"]
    s, ak = trace(tool, fx), fx["appkit"]
    lift = phases(fx, (4, 8))[-1]
    worst = stretch_against(s, ak, 0, 0.0, lift)
    # Once back in range, x follows the fingers.
    back = [v for v in s if v[0] <= lift and v[1] > 0.5]
    off = max([abs(v[1] - fingers(fx, v[0])[0]) for v in back] or [99.0])
    end = s[-1][1:]
    ok = (worst <= 2.5 and off <= 0.5 and all(abs(a - b) <= 1 for a, b in zip(end, ak[-1][1:]))
          and min(v[1] for v in s) < -5)
    verdict("pan.edge.reverse", ok, {"worst_stretch_against_appkit": worst, "in_range_off_fingers": round(off, 2),
                                     "end": [round(v, 2) for v in end], "appkit_end": ak[-1][1:]})

    fx = fxs["free-edge-catch"]
    s = trace(tool, fx)
    touch, lifts = phases(fx, (128,))[-1], phases(fx, (4, 8))
    release = lifts[-1]
    # Held from the frame after the touch to the frame before the fingers leave.
    hold = [v[1] for v in s if touch + 0.02 <= v[0] <= release - 0.01]
    moved = round(max(hold) - min(hold), 2) if hold else None
    end = s[-1][1:]
    ok = bool(hold) and hold[0] < -1 and moved <= 0.3 and abs(end[0]) <= 0.5 and abs(end[1] - fx["start"][1]) <= 0.5
    verdict("pan.edge.catch", ok, {"caught_at": round(hold[0], 2) if hold else None, "moved_while_held": moved,
                                   "end": [round(v, 2) for v in end]})

    for name, check_name in (("free-edge-flick-in", "pan.edge.flick-in"), ("free-corner-flick-in", "pan.corner.flick-in")):
        fx = fxs[name]
        s, ak = trace(tool, fx), fx["appkit"]
        lift = phases(fx, (4, 8))[-1]
        corner = name.startswith("free-corner")
        axes = (0, 1) if corner else (0,)
        at_lift = [v for v in s if v[0] < lift][-1][1:]  # the last frame drawn before the lift
        crossed = [next((v[0] for v in s if v[0] >= lift and v[1 + a] > 0), None) for a in axes]
        end = s[-1][1:]
        ok = (all(at_lift[a] < -1 for a in axes) and all(c is not None and c - lift <= 0.1 for c in crossed)
              and all(end[a] >= 150 for a in axes))
        verdict(check_name, ok, {"past_edge_at_lift": [round(at_lift[a], 2) for a in axes],
                                 "crossed_after_lift_s": [None if c is None else round(c - lift, 3) for c in crossed],
                                 "end": [round(v, 2) for v in end], "appkit_end": ak[-1][1:]})
