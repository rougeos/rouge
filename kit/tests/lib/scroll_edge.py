"""A lift past an end, against a native list under real fingers (kit/docs/scrolling.md, "A lift
past an end"; T331), headless, through crates/backend-rune/examples/scroll_trace.rs over a one-way
list as tall as the native one was.

tests/data/scroll-edge/native-lifts.json holds 10 runs of the owner's strokes past the top of a
native list (tests/bench/scroll_edge_lifts.py): each run starts at rest at the top, every stroke
pulls past it and lifts there, and each next stroke begins while the list is still springing
back. 34 lifts, at 1,100 to 20,000 points per second, the deepest 244 points past the top.

- scroll.edge.lifts: the deepest stretch after each lift, ours over the native list's, is within
  4% at the median and 10% for every lift, and every run follows what the native list drew
  within 2 points (rms, the median of the runs; whole points towards zero as AppKit draws them,
  its drawing lag taken out, the best of 0 to 25 ms for each run).
- scroll.edge.lifts.earlier: the switch's other side (`SCROLL_LIFT=earlier`, the canvas entry's
  "Lift past an edge: earlier") still carries 0.31 of the fingers' speed into the return: the
  median of the same ratios is at least 1.05, so the default cannot change without a check
  saying so.
"""
import json
import math
import os
import statistics
import subprocess
import tempfile

FPS = 1000
LEAD = 0.1  # scroll_trace posts the first event 0.1 s into its trace


def trace(tool, ep, lift=None):
    g = {"name": ep["name"], "start": 0, "events": ep["events"]}
    env = dict(os.environ, SCROLL_VIEW_H=str(ep["view_h"]))
    if lift:
        env["SCROLL_LIFT"] = lift
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(g, f)
    try:
        r = subprocess.run([tool, f.name, str(FPS)], capture_output=True, text=True, timeout=180, env=env)
    finally:
        os.unlink(f.name)
    return json.loads(r.stdout)["samples"]


def at(samples, t):
    """Our offset at trace time t (the last frame at or before it)."""
    i = min(len(samples) - 1, max(0, int(round(t * FPS))))
    while i > 0 and samples[i][0] > t + 1e-9:
        i -= 1
    return samples[i][1]


def compare(tool, ep, lift=None):
    s = trace(tool, ep, lift)
    best = None
    for lag_ms in range(0, 26):
        lag = lag_ms / 1000
        err = [math.trunc(at(s, LEAD + t - lag)) - y for t, y in ep["frames"]]
        rms = math.sqrt(sum(e * e for e in err) / len(err))
        if best is None or rms < best[0]:
            best = (rms, lag_ms)
    ratios = []
    for lf in ep["lifts"]:
        ours = min(y for t, y in s if LEAD + lf["from"] <= t < LEAD + lf["to"])
        ratios.append(ours / lf["deepest"])
    return best, ratios


def run(check, tool, kit):
    if not os.path.exists(tool):
        check("scroll-edge", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    fx = json.load(open(os.path.join(kit, "tests", "data", "scroll-edge", "native-lifts.json")))
    rms, ratios = [], []
    for ep in fx["episodes"]:
        (r, _), rs = compare(tool, ep)
        rms.append(r)
        ratios += rs
    ratios.sort()
    med = statistics.median(ratios)
    check("scroll.edge.lifts", 0.96 <= med <= 1.04 and 0.90 <= ratios[0] and ratios[-1] <= 1.10 and statistics.median(rms) <= 2.0,
          {"lifts": len(ratios), "deepest_ours_over_native_median": round(med, 3),
           "least": round(ratios[0], 3), "most": round(ratios[-1], 3),
           "run_rms_pt_median": round(statistics.median(rms), 2), "run_rms_pt_worst": round(max(rms), 2)})
    earlier = sorted(x for ep in fx["episodes"] for x in compare(tool, ep, "earlier")[1])
    check("scroll.edge.lifts.earlier", statistics.median(earlier) >= 1.05,
          {"deepest_ours_over_native_median": round(statistics.median(earlier), 3),
           "least": round(earlier[0], 3), "most": round(earlier[-1], 3)})
