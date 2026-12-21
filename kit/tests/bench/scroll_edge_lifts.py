#!/usr/bin/env python3
"""Lifts past the top of a native list, from the AppKit reference's recordings of real fingers
(kit/apps/canvas/dev/open-appkit-ref; the line format is at the top of
tests/bench/appkit/akref.swift): every run of two-finger strokes that starts with the list at rest
at its top, each stroke pulling past the top and lifting there, and each next one begun while the
list is still past the top (a pull that catches the return). Per run: the finger events (numbers
only, times from the run's first event, by the system's own timestamps) and the offsets the list
drew; per lift, the deepest stretch the list drew before the next touch (kit/docs/scrolling.md,
"A lift past an end").

    python3 tests/bench/scroll_edge_lifts.py FILE[:H]...                 a table, one line a lift
    python3 tests/bench/scroll_edge_lifts.py FILE[:H]... --fixture NAME > tests/data/scroll-edge/NAME.json

H is the list's height in points in that recording (the reference's window: 480, the default,
unless the canvas's long list was open; the knob's length says it, kit/docs/scrolling.md,
"Past an end"). The fixture is read by tests/lib/scroll_edge.py.
"""
import argparse
import json

PHASES = {1: 1, 4: 2, 8: 4}  # began, moved, ended (the recording's NSEvent phases) as scroll_trace's


def load(path):
    evs, frs = [], []
    for line in open(path):
        try:
            d = json.loads(line)
        except ValueError:
            continue
        if d.get("k") == "ev" and d.get("sv", "outer") == "outer":
            evs.append(d)
        elif d.get("k") == "fr":
            frs.append((d["t"], float(d["y"])))
    evs.sort(key=lambda e: e["t"])
    frs.sort()
    return evs, frs


def strokes(evs):
    """Finger strokes, began to ended; the system's momentum events are left out (our scrolling
    drops them, and a native list's return does not follow them)."""
    out, cur = [], None
    for e in evs:
        if e["momentum"]:
            continue
        if e["phase"] == 1:
            cur = [e]
            out.append(cur)
        elif cur is not None and e["phase"] in PHASES:
            cur.append(e)
    return [s for s in out if s[-1]["phase"] == 8]


def drawn_before(frs, t):
    ys = [y for ft, y in frs if ft <= t]
    return ys[-1] if ys else None


def runs(evs, frs):
    ss = strokes(evs)
    out, i = [], 0
    while i < len(ss):
        y0 = drawn_before(frs, ss[i][0]["t"])
        if y0 is None or abs(y0) > 0.01:
            i += 1
            continue
        run, j = [ss[i]], i + 1
        while j < len(ss):
            y = drawn_before(frs, ss[j][0]["t"])
            if y is None or y >= -0.5:
                break
            run.append(ss[j])
            j += 1
        end = ss[j][0]["t"] if j < len(ss) else run[-1][-1]["t"] + 1.5
        frames = [(t, y) for t, y in frs if run[0][0]["t"] <= t < end]
        # Every stroke pulls past the top (outwards) and the list went past it.
        if all(sum(e["dy"] for e in s) > 0 for s in run) and min(y for _, y in frames) < -3:
            out.append((run, frames, end))
        i = j
    return out


def episode(run, frames, end, name, h):
    t0 = run[0][0]["hw"]
    events = [{"t": round(e["hw"] - t0, 5), "dx": 0, "dy": float(e["dy"]), "phase": PHASES[e["phase"]], "momentum": 0}
              for s in run for e in s]
    # Frames on the events' clock: the recording's own times of both are the same clock.
    fr = [[round(t - t0, 5), y] for t, y in frames]
    lifts = []
    for k, s in enumerate(run):
        start, stop = s[0]["t"], run[k + 1][0]["t"] if k + 1 < len(run) else end
        deepest = min(y for t, y in frames if start <= t < stop)
        lifts.append({"from": round(s[0]["hw"] - t0, 5), "lift": round(s[-1]["hw"] - t0, 5),
                      "to": round((run[k + 1][0]["hw"] if k + 1 < len(run) else end) - t0, 5),
                      "pulled": sum(e["dy"] for e in s), "deepest": deepest})
    return {"name": name, "view_h": h, "events": events, "frames": fr, "lifts": lifts}


def main():
    a = argparse.ArgumentParser()
    a.add_argument("files", nargs="+")
    a.add_argument("--fixture")
    args = a.parse_args()
    eps = []
    for arg in args.files:
        path, _, h = arg.partition(":")
        evs, frs = load(path)
        for run, frames, end in runs(evs, frs):
            eps.append(episode(run, frames, end, f"run-{len(eps) + 1:02d}", float(h or 480)))
    if args.fixture:
        print(json.dumps({
            "name": args.fixture,
            "recorded": "a native NSScrollView list under the owner's fingers on a MacBook trackpad (the AppKit "
                        "reference), runs of strokes past its top: finger events only (vertical deltas, the "
                        "system's own times from each run's first event) and the offsets the list drew",
            "episodes": eps}, separators=(",", ":")))
        return
    print(f"{'run':7} {'height':>6} {'stroke':>6} {'pulled':>7} {'deepest':>8}")
    for ep in eps:
        for k, lift in enumerate(ep["lifts"]):
            print(f"{ep['name']:7} {ep['view_h']:6.0f} {k + 1:6d} {lift['pulled']:7.0f} {lift['deepest']:8.1f}")


main()
