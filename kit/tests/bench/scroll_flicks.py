#!/usr/bin/env python3
"""Flicks from a scroll recording (the canvas's recorder, KIT_SCROLL_RECORD; docs/scrolling.md)
as a replay fixture for tests/data/scroll: for every flick whose momentum macOS ran to its end
(not cut by the next touch or an end of the list), the finger events, the moment the fingers
lifted, and what macOS's own momentum did (its start speed, distance, time until slower than
2 points a frame, and speed a quarter of a second after the lift). Only numbers are kept.
  python3 scroll_flicks.py REC.jsonl NAME > tests/data/scroll/NAME.json

The scroll-replay conformance check feeds each flick's finger events to our physics headless
and compares its glide with macOS's (tests/conformance/run.py)."""
import json, sys

NS_TO_CG = {1: 1, 2: 2, 4: 2, 8: 4, 16: 4, 32: 128, 128: 128}
SLOW = 120.0  # points per second: 2 points a frame at 60 Hz
MID = 0.25


def gestures(rows):
    out, cur = [], None
    for e in rows:
        if e.get("k") != "ev":
            continue
        mom = bool(e.get("ns_momentum"))
        if not mom and e.get("ns_phase") in (1, 128) and (cur is None or cur["finger"] and cur["finger"][-1]["ns_phase"] != 128):
            if cur:
                out.append(cur)
            cur = {"finger": [], "mom": []}
        if cur is not None:
            (cur["mom"] if mom else cur["finger"]).append(e)
    if cur:
        out.append(cur)
    return out


def macos(m, lift):
    sp = [(b["t"] - lift, abs(b["dy"]) / (b["t"] - a["t"])) for a, b in zip(m, m[1:]) if b["t"] - a["t"] > 0.004]
    return {"start": round(max(v for _, v in sp[:3])), "distance": abs(sum(e["dy"] for e in m)),
            "slow": round(next((t for t, v in sp[1:] if v < SLOW), m[-1]["t"] - lift), 3),
            "mid": round(next((v for t, v in sp if t >= MID), 0))}


def main():
    rows = []
    for line in open(sys.argv[1]):
        try:
            rows.append(json.loads(line))
        except ValueError:
            pass
    flicks = []
    for g in gestures(rows):
        f, m = g["finger"], g["mom"]
        nz = [e for e in m if e["dy"] != 0]
        if sum(1 for e in f if e["dy"]) < 3 or len(nz) < 6 or abs(nz[-1]["dy"]) > 4:
            continue
        if any(e["ns_phase"] in (1, 128) for e in f[1:]):
            continue  # touched again during the glide
        t0 = f[0]["t"]
        lift = next((e["t"] for e in f if e["ns_phase"] in (8, 16)), None)
        if lift is None:
            continue
        mac = macos(m, lift)
        if mac["start"] < 300:
            continue
        events = [{"t": round(e["t"] - t0, 4), "dx": 0.0, "dy": e["dy"], "phase": NS_TO_CG.get(e["ns_phase"], 2), "momentum": 0} for e in f]
        flicks.append({"events": events, "lift": round(lift - t0, 4), "macos": mac})
    print(json.dumps({"name": sys.argv[2], "start": 14000.0, "flicks": flicks}, separators=(",", ":")))


if __name__ == "__main__":
    main()
