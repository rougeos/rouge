#!/usr/bin/env python3
"""Makes a fixture of real lifts from the owner's canvas recordings (KIT_SCROLL_RECORD; the line
format is in crates/backend-rune/src/scroll_record.rs): each mostly vertical two-finger stroke
that ended with the fingers lifting, its finger events (numbers only, times from its first
event), and whether macOS sent momentum after it, which is when a native list glides
(kit/docs/scrolling.md, "When a lift glides").

    python3 tests/bench/scroll_lift_fixture.py NAME FILE... > tests/data/scroll-lifts/NAME.json

It keeps every lift after which macOS sent no momentum but the launch of a native list's
physics with no threshold (the newest movement weighted 0.2) would have glided, and as many
lifts after which it did send momentum and that launch glides at least 20 points, spread evenly
over the recordings, up to `--most` of each.
"""
import argparse
import json

PHASES = {"began": 1, "moved": 2, "ended": 4}


def launch(events, lift):
    """The fitted launch with no threshold (points per second), as the renderer measures it."""
    pts, cum = [], 0.0
    for e in events:
        cum += e["dy"]
        if pts and e["hw"] - pts[-1][0] >= 0.1:
            pts = []
        if pts and abs(e["hw"] - pts[-1][0]) < 1e-9:
            pts[-1] = (e["hw"], cum)
        else:
            pts.append((e["hw"], cum))
    if len(pts) < 2 or lift - pts[-1][0] >= 0.1:
        return 0.0
    anchor, avg = None, None
    for t, x in pts[-16:]:
        if anchor is None:
            anchor = (t, x)
            continue
        dt = t - anchor[0]
        if dt < 0.002:
            continue
        v = (x - anchor[1]) / dt
        avg = v if avg is None or dt > 0.2 else 0.2 * v + 0.8 * avg
        anchor = (t, x)
    v = avg or 0.0
    return 0.0 if abs(v) < 40 else v


def glide(v):
    v = abs(v)
    return v * 0.063 * v ** (1 / 3) / 4


def lifts(path):
    ev = []
    for line in open(path):
        try:
            e = json.loads(line)
        except ValueError:
            continue
        if e.get("k") == "ev" and e.get("unit") == "pt" and "hw" in e:
            ev.append(e)
    for j, e in enumerate(ev):
        if e["os_momentum"] or e["phase"] != "ended" or e.get("ns_phase") == 16:
            continue
        stroke, k = [], j - 1
        while k >= 0 and not ev[k]["os_momentum"]:
            stroke.insert(0, ev[k])
            if ev[k]["phase"] == "began":
                break
            k -= 1
        if not stroke or stroke[0]["phase"] != "began" or sum(1 for s in stroke if s["dy"]) < 3:
            continue
        if abs(sum(s["dy"] for s in stroke)) <= abs(sum(s["dx"] for s in stroke)):
            continue
        momentum = j + 1 < len(ev) and ev[j + 1]["os_momentum"] and ev[j + 1].get("ns_momentum") == 1
        t0 = stroke[0]["hw"]
        events = [{"t": round(s["hw"] - t0, 5), "dx": 0, "dy": s["dy"], "phase": PHASES[s["phase"]], "momentum": 0}
                  for s in stroke + [e]]
        yield {"momentum": momentum, "launch": round(launch(stroke, e["hw"])), "events": events}


def spread(items, most):
    if len(items) <= most:
        return items
    step = len(items) / most
    return [items[int(i * step)] for i in range(most)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("name")
    ap.add_argument("files", nargs="+")
    ap.add_argument("--most", type=int, default=40)
    a = ap.parse_args()
    found = [x for f in a.files for x in lifts(f)]
    stops = spread([x for x in found if not x["momentum"] and x["launch"] != 0], a.most)
    glides = spread([x for x in found if x["momentum"] and glide(x["launch"]) >= 20], a.most)
    print(json.dumps({
        "name": a.name,
        "recorded": "the owner's two-finger strokes on a MacBook trackpad, as our canvas received them on macOS "
                    "(finger events only, vertical deltas, times from each stroke's first event); momentum: "
                    "whether macOS sent momentum events after the lift",
        "start": 14000,
        "lifts": stops + glides,
    }, separators=(",", ":")))


if __name__ == "__main__":
    main()
