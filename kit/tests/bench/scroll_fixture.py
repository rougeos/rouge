#!/usr/bin/env python3
"""Turns a recording of the AppKit reference (an NSScrollView fed a gesture, docs/scrolling.md)
into a replay fixture for the scroll-replay check: the scroll events AppKit received (its own
timestamps, deltas and phases) and the offsets it drew, from the gesture's first event.

    scroll_fixture.py GESTURE.appkit.jsonl OUT.json "where it was recorded" [--mode M --start N --name NAME]

--mode system-glide makes a fixture for the platform's glide with our edges (the system's momentum
events followed). AppKit in the VM glides farther than the scripted momentum it is sent, so for
that mode --start places the end where the events reach it at the speed AppKit reached it with,
and the check compares the frames from each side's own crossing of the end (run.py,
t_scroll_replay).
"""
import json, sys

PHASE = {32: 128, 1: 1, 2: 2, 4: 2, 8: 4, 16: 8, 0: 0}  # NSEventPhase -> CGScrollPhase
MOM = {0: 0, 1: 1, 2: 2, 4: 2, 8: 3}
src, out, where = sys.argv[1], sys.argv[2], sys.argv[3]
opt = lambda k: sys.argv[sys.argv.index(k) + 1] if k in sys.argv else None
ev, fr = [], []
for line in open(src):
    r = json.loads(line)
    (ev if r["k"] == "ev" else fr).append(r)
t0 = ev[0]["hw"]
pre = [f for f in fr if f["t"] < t0]
start = pre[-1]["y"] if pre else 0
frames = [[0.0, start]] + [[round(f["t"] - t0, 4), f["y"]] for f in fr if f["t"] >= t0]
events = [dict(t=round(e["hw"] - t0, 4), dx=e["dx"], dy=e["dy"], phase=PHASE.get(e["phase"], 0), momentum=MOM.get(e["momentum"], 0),
               **({} if e.get("precise", True) else {"line": True})) for e in ev]
name = opt("--name") or src.split("/")[-1].split(".")[0]
fx = dict(name=name, recorded=where, start=start, events=events, appkit=frames)
if opt("--mode"):
    fx["mode"] = opt("--mode")
if opt("--start"):
    fx["appkit_start"], fx["start"] = start, float(opt("--start"))
json.dump(fx, open(out, "w"), separators=(",", ":"))
print(name, len(events), "events", len(frames), "frames")
