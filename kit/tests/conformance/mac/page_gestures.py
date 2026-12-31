#!/usr/bin/env python3
"""Writes the trackpad strokes that are made over a recording page (packages/web/test/web_gestures.html),
in the form of mac/post_scroll.swift, and sums up what the page was given of them.

    page_gestures.py FOLDER              write the strokes
    page_gestures.py --sum FOLDER RUN... each RUN folder holds STROKE.page, the page's log while it was made
"""
import collections, json, os, sys

MAY_BEGIN, BEGAN, CHANGED, ENDED, CANCELLED = 128, 1, 2, 4, 8
M_BEGIN, M_ON, M_END = 1, 2, 3
F = 1 / 60


def stroke(deltas, t=0.0, rests=True):
    """The fingers touch, move by each (dx, dy), and lift."""
    events = [{"t": t, "phase": MAY_BEGIN, "momentum": 0}] if rests else []
    events.append({"t": t + 0.05, "phase": BEGAN, "momentum": 0, "dx": deltas[0][0], "dy": deltas[0][1]})
    for i, (dx, dy) in enumerate(deltas[1:], 1):
        events.append({"t": t + 0.05 + i * F, "phase": CHANGED, "momentum": 0, "dx": dx, "dy": dy})
    events.append({"t": t + 0.05 + len(deltas) * F, "phase": ENDED, "momentum": 0})
    return events


def momentum(events, dy, count):
    """The system's momentum after a lift."""
    t = events[-1]["t"] + F
    for i in range(count):
        events.append({"t": t + i * F, "phase": 0, "momentum": M_BEGIN if i == 0 else M_ON, "dy": round(dy * 0.93 ** i) or -1})
    return t + count * F


def thrown(count):
    events = stroke([(0, -30)] * 8)
    return events, momentum(events, -30, count)


def pinch(steps, by):
    events = [{"t": 0.0, "magnify": 0, "phase": BEGAN}]
    events += [{"t": F * i, "magnify": by, "phase": CHANGED} for i in range(1, steps + 1)]
    events.append({"t": F * (steps + 1), "magnify": 0, "phase": ENDED})
    return events


def gestures():
    slow = stroke([(0, -3)] * 30)
    whole, end = thrown(45)
    whole.append({"t": end, "phase": 0, "momentum": M_END})
    # A touch during the momentum: the system ends it, and the fingers rest and lift with no movement.
    caught, end = thrown(12)
    caught += [{"t": end, "phase": 0, "momentum": M_END}, {"t": end + 0.01, "phase": MAY_BEGIN, "momentum": 0},
               {"t": end + 0.2, "phase": CANCELLED, "momentum": 0}]
    sideways = stroke([(-8, 0)] * 25)
    turning = stroke([(0, -6)] * 12 + [(-3, -3)] * 6 + [(-8, 0)] * 10 + [(0, 6)] * 10)
    return {"slow": slow, "throw": whole, "caught": caught, "sideways": sideways, "turning": turning,
            "pinch": pinch(20, 0.03)}


def add(events, key):
    return sum(e.get(key, 0) for e in events)


def summed(strokes, runs):
    for run in runs:
        for name in gestures():
            page = [json.loads(line) for line in open(os.path.join(run, name + ".page"))]
            sent = json.load(open(os.path.join(strokes, name + ".json")))["events"]
            wheel = [e for e in page if e["k"] == "wheel"]
            scroll = [e for e in page if e["k"] == "scroll"]
            moved = (scroll[-1]["sx"] - page[0]["sx"], scroll[-1]["sy"] - page[0]["sy"]) if scroll else (0, 0)
            print(f"{run} {name}: sent {len(sent)} events, {add(sent, 'dx')} by {add(sent, 'dy')}, magnify {add(sent, 'magnify'):.2f}; "
                  f"page {len(wheel)} wheel, {add(wheel, 'dx')} by {add(wheel, 'dy')}, wheelDeltaY {add(wheel, 'wdy')}, moved {moved}, "
                  f"{dict(collections.Counter(e['k'] for e in page))}")


if __name__ == "__main__":
    if sys.argv[1] == "--sum":
        sys.exit(summed(sys.argv[2], sys.argv[3:]))
    os.makedirs(sys.argv[1], exist_ok=True)
    for name, events in gestures().items():
        with open(os.path.join(sys.argv[1], name + ".json"), "w") as f:
            json.dump({"events": events}, f)
