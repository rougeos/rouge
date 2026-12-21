"""When a lift glides (kit/docs/scrolling.md, "When a lift glides"; T220), headless, through
crates/backend-rune/examples/scroll_trace.rs over a one-way list.

tests/data/scroll-lifts/lifts.json holds 80 of the owner's real two-finger strokes on our canvas
(tests/bench/scroll_lift_fixture.py): 40 after which macOS sent no momentum, so a native list
stays where the fingers left it, although the fitted launch alone would glide (strokes that slow
to a stop under the fingers), and 40 after which it sent momentum and a native list glides at
least 20 points.

- scroll.lift.stays: at least 80% of the first 40 move under 2 pt after the lift (2 of 40 did
  before T220's renderer patch).
- scroll.lift.glides: at least 90% of the others glide on more than 2 pt after the lift.
"""
import json
import os
import subprocess
import tempfile

from verdicts import known_or_check

# Until the renderer's pin carries kit/patches/rune/proposed/one-scroll-path.patch (T220), the
# check prints KNOWN; once it does, FIXED, and this mark goes.
PATCH = "T220: the renderer patch one-scroll-path.patch is not on the pin yet"

FPS = 120
LEAD = 0.1


def after_lift(tool, start, events):
    """How far the list moves from the frame the fingers lift on to where it comes to rest."""
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump({"name": "lift", "start": start, "events": events}, f)
    try:
        r = subprocess.run([tool, f.name, str(FPS)], capture_output=True, text=True, timeout=120)
    finally:
        os.unlink(f.name)
    s = json.loads(r.stdout)["samples"]
    lift = LEAD + events[-1]["t"]
    at = next(v[1] for v in s if v[0] >= lift)
    return abs(s[-1][1] - at)


def run(check, tool, kit):
    if not os.path.exists(tool):
        check("scroll-lift", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    fx = json.load(open(os.path.join(kit, "tests", "data", "scroll-lifts", "lifts.json")))
    moved = {True: [], False: []}
    for lift in fx["lifts"]:
        moved[lift["momentum"]].append(after_lift(tool, fx["start"], lift["events"]))
    stays = [d for d in moved[False] if d < 2]
    glides = [d for d in moved[True] if d > 2]
    drift = sorted(moved[False])
    known_or_check("scroll.lift.stays", len(stays) >= 0.8 * len(moved[False]),
                   {"stayed": f"{len(stays)} of {len(moved[False])}", "moved_median_pt": round(drift[len(drift) // 2], 1),
                    "moved_most_pt": round(drift[-1], 1)}, PATCH)
    check("scroll.lift.glides", len(glides) >= 0.9 * len(moved[True]),
          {"glided": f"{len(glides)} of {len(moved[True])}", "shortest_pt": round(min(moved[True]), 1)})
