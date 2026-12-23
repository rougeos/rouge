"""Under reduced motion, a flick onto a snap point still glides to it, and a scroll asked by code
to a snap point still jumps (T469; kit/docs/scrolling.md, "Under Reduce Motion"). Headless,
through crates/backend-rune/examples/scroll_trace.rs over a list whose rows, 100 points tall, are
each a snap point; reduced motion asked for through the hook the renderer reads for the system's
setting.

The flick is one of the owner's strokes that glides (tests/data/scroll-lifts/lifts.json, the
first with the system's momentum after it).

- scroll.reduced.snap-flick-glides: with reduced motion asked for, the list moves on after the lift
  over at least MIN_FRAMES frames and rests on a snap point, the same one as without it.
- scroll.reduced.code-snap-jumps: a scroll asked by code to a snap point, a 300 ms glide, is there
  on the first frame after it was asked with reduced motion, and is still on its way then without.
"""
import json
import os
import subprocess
import tempfile

FPS = 120
LEAD = 0.1
ROW = 100.0
MIN_FRAMES = 10


def trace(tool, g):
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(g, f)
    try:
        r = subprocess.run([tool, f.name, str(FPS)], capture_output=True, text=True, timeout=120)
    finally:
        os.unlink(f.name)
    return json.loads(r.stdout)["samples"]


def flick(tool, start, events, reduced):
    s = trace(tool, {"name": "snap-flick", "layout": "snap", "reduced": reduced, "start": start, "events": events})
    lift = LEAD + events[-1]["t"]
    at = next(v[1] for v in s if v[0] >= lift)
    after = [v[1] for v in s if v[0] >= lift]
    moving = sum(1 for a, b in zip(after, after[1:]) if abs(b - a) > 0.05)
    rest = s[-1][1]
    return {"at_lift": round(at, 1), "rest": round(rest, 1), "frames_moving": moving,
            "on_snap": abs(rest / ROW - round(rest / ROW)) < 0.01}


def code(tool, reduced):
    target = 1500.0
    s = trace(tool, {"name": "snap-code", "layout": "snap", "reduced": reduced, "start": 0,
                     "events": [{"t": 0.2, "scroll_to": target, "glide_ms": 300}]})
    asked = LEAD + 0.2
    first = next(v[1] for v in s if v[0] > asked + 1e-9)
    return {"asked": target, "first_frame": round(first, 1), "rest": round(s[-1][1], 1)}


def run(check, tool, kit):
    if not os.path.exists(tool):
        check("scroll-reduced", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    fx = json.load(open(os.path.join(kit, "tests", "data", "scroll-lifts", "lifts.json")))
    lift = next(l for l in fx["lifts"] if l["momentum"])
    off = flick(tool, fx["start"], lift["events"], False)
    on = flick(tool, fx["start"], lift["events"], True)
    check("scroll.reduced.snap-flick-glides",
          on["frames_moving"] >= MIN_FRAMES and on["on_snap"] and on["rest"] == off["rest"],
          {"reduced": on, "not_reduced": off, "min_frames": MIN_FRAMES})
    c_off, c_on = code(tool, False), code(tool, True)
    check("scroll.reduced.code-snap-jumps",
          c_on["first_frame"] == c_on["asked"] == c_on["rest"] and c_off["first_frame"] != c_off["asked"] and c_off["rest"] == c_off["asked"],
          {"reduced": c_on, "not_reduced": c_off})
