"""Panning a view that scrolls both ways (kit/docs/scrolling.md, "Both ways"), headless: each
fixture in tests/data/scroll-both holds a two-finger gesture as AppKit's scroll view received it
over a 4,000 x 4,000 grid in 600 x 500 points, and what it drew, with predominant-axis scrolling
on (locked) and off (free). The same events go through our physics
(crates/backend-rune/examples/scroll_trace.rs, its two-way grid) with `panning` locked or free.

- Locked: one axis moves, the other never does, whatever the path (ours keeps the axis the
  gesture starts on for the whole gesture and its glide; AppKit picks it again at each event,
  so a curved path moves it on both: a known difference, kept).
- Free, fingers held still before they lift: both axes follow the fingers at every event, and
  rest where their path ends, as AppKit's do.
- Free, a flick: both axes glide on, each from its own speed, as AppKit's do (two glides, not one
  along the flick): each axis glides as far as the same movements on that axis alone take it
  (within a point), and a diagonal flick's two glides keep AppKit's proportion (within 15%).
  AppKit's own distances are not compared: the momentum it was sent in the VM is scripted. A
  flick that turns from vertical to horizontal glides further horizontally than vertically, and
  less far vertically than its vertical movements alone would: an axis that stays still while
  the other moves counts as still.
- Free, a flick toward a corner: the axis that reaches its edge stretches past it and comes back
  to it while the other is still gliding.
- A vertical-only list under a mostly horizontal gesture does not move (the AppKit preset's
  cross-axis rule), locked or free.
"""
import glob
import json
import os
import subprocess
import tempfile

LEAD = 0.1  # scroll_trace posts the first event 0.1 s into its trace
FPS = 120


def trace(tool, fx, panning=None):
    g = dict(fx)
    if panning:
        g["panning"] = panning
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(g, f)
    try:
        r = subprocess.run([tool, f.name, str(FPS)], capture_output=True, text=True, timeout=120)
    finally:
        os.unlink(f.name)
    return json.loads(r.stdout)["samples"]


def finger(fx):
    """Where the fingers' path ends, as offsets ([x, y]: the content follows them)."""
    ev = [e for e in fx["events"] if not e.get("momentum")]
    return [fx["start"][0] - sum(e["dx"] for e in ev), fx["start"][1] - sum(e["dy"] for e in ev)]


def lift(fx):
    return max(e["t"] for e in fx["events"] if e["phase"] in (4, 8))


def at(s, t):
    """Ours at time `t` of the gesture (the sample drawn just after it)."""
    t += LEAD
    return next((v for v in s if v[0] >= t), s[-1])


def run(check, tool, kit):
    if not os.path.exists(tool):
        check("pan-both", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    fxs = {os.path.basename(p)[:-5]: json.load(open(p)) for p in sorted(glob.glob(os.path.join(kit, "tests", "data", "scroll-both", "*.json")))}
    for name, fx in fxs.items():
        s = trace(tool, fx)
        sx, sy = fx["start"]
        ak = fx["appkit"][-1]
        end = [round(s[-1][1], 2), round(s[-1][2], 2)]
        moved = [round(max(abs(v[1] - sx) for v in s), 2), round(max(abs(v[2] - sy) for v in s), 2)]
        info = {"ours_end": end, "appkit_end": ak[1:], "start": fx["start"], "ours_moved": moved}
        if fx["panning"] == "locked":
            # One axis, the whole way: the other is still.
            ok = min(moved) < 0.5 and max(moved) > 50
            if name == "locked-diagonal":
                ok = ok and abs(end[0] - ak[1]) <= 1 and abs(end[1] - ak[2]) <= 1
            check(f"pan.{name}", ok, info)
            continue
        if "flick" not in name:
            # Held still before lifting: at every event both axes are where the fingers took
            # them, and they rest at the end of the path, as AppKit's.
            # The trace feeds every event due by a frame before drawing it.
            lt, worst = lift(fx), 0.0
            for v in s:
                if v[0] - LEAD > lt:
                    break
                due = [e for e in fx["events"] if LEAD + e["t"] <= v[0] + 1e-9]
                p = [sx - sum(e["dx"] for e in due), sy - sum(e["dy"] for e in due)]
                worst = max(worst, abs(v[1] - p[0]), abs(v[2] - p[1]))
            want = finger(fx)
            ok = worst <= 0.5 and all(abs(a - b) <= 0.5 for a, b in zip(end, want)) and all(abs(a - b) <= 1 for a, b in zip(end, ak[1:]))
            check(f"pan.{name}", ok, {**info, "finger_end": want, "worst_off_fingers": round(worst, 2)})
            continue
        # A flick: each axis's glide (from where the fingers lift to where it rests), against
        # AppKit's.
        lt = lift(fx)
        ours_lift = at(s, lt)[1:]
        ak_lift = next((f for f in fx["appkit"] if f[0] >= lt + 0.02), fx["appkit"][-1])[1:]
        g_ours = [end[0] - ours_lift[0], end[1] - ours_lift[1]]
        g_ak = [ak[1] - ak_lift[0], ak[2] - ak_lift[1]]
        info.update({"glide_ours": [round(v, 1) for v in g_ours], "glide_appkit": g_ak})
        if name == "free-edge-flick":
            # x runs into its edge (0) and stretches past it, then comes back to it; y is still
            # gliding when x is deepest, and glides about as far as AppKit's.
            deep = min(s, key=lambda v: v[1])
            later = [v for v in s if v[0] > deep[0]]
            y_moving = bool(later) and abs(later[min(len(later) - 1, 12)][2] - deep[2]) > 1
            ok = deep[1] < -0.5 and abs(end[0]) <= 0.5 and y_moving and abs(g_ours[1] - g_ak[1]) <= 0.15 * abs(g_ak[1])
            check(f"pan.{name}", ok, {**info, "x_deepest": round(deep[1], 2), "y_moving_then": y_moving})
            continue
        # Each axis alone: the same events with the other axis's movements taken out.
        alone = []
        for axis in (0, 1):
            one = dict(fx, events=[dict(e, **({"dy": 0} if axis == 0 else {"dx": 0})) for e in fx["events"]])
            a = trace(tool, one)
            alone.append(round(a[-1][1 + axis] - at(a, lt)[1 + axis], 1))
        info["glide_alone"] = alone
        own = all(abs(o - a) <= 1 for o, a in zip(g_ours, alone))
        if name == "free-diagonal-flick":
            ratio, ak_ratio = g_ours[0] / g_ours[1], g_ak[0] / g_ak[1]
            info.update({"ratio_ours": round(ratio, 2), "ratio_appkit": round(ak_ratio, 2)})
            ok = own and abs(ratio - ak_ratio) <= 0.15 * ak_ratio
        else:
            ok = g_ours[0] > g_ours[1] > -0.5 and g_ours[1] < alone[1] - 1
        check(f"pan.{name}", ok, info)
    # A vertical-only list under a diagonal gesture, more horizontal than vertical: it stays.
    g = {"name": "list-diagonal", "start": 200, "events": fxs["free-diagonal"]["events"]}
    for panning in ("locked", "free"):
        s = trace(tool, g, panning)
        worst = max(abs(v[1] - 200) for v in s)
        check(f"pan.list-diagonal.{panning}", worst < 0.5, {"moved": round(worst, 2)})
