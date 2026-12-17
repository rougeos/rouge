#!/usr/bin/env python3
"""Flicks of a real trackpad on a native list, from a recording of the AppKit reference
(`kit/apps/canvas/dev/open-appkit-ref`, `tests/bench/appkit/akref.swift`), as a replay fixture for
tests/data/scroll: for every flick whose glide the list drew (cut where it reaches an end of the
list, by the next touch, or where the system's momentum ends, as a native list stops then), the
finger events with their own timestamps, and the offsets the list drew from the lift on, with the
cubic glide fitted to them (kit/docs/scrolling.md, "As a native Mac list"). Only numbers are kept.

  python3 scroll_native_flicks.py NAME REC.jsonl [REC.jsonl ...] > tests/data/scroll/NAME.json
  python3 scroll_native_flicks.py --launch REC.jsonl [...]   # the launch fit, per weight

The scroll-replay conformance check feeds each flick's finger events to our physics headless and
compares our glide with the one the native list drew (tests/conformance/run.py)."""
import json
import math
import statistics
import sys

K = 0.063  # the native glide: v0 (1 - t/T)^3, T = K v0^(1/3)
ROW, ROWS = 28.0, 60  # the reference's list (open-appkit-ref)
NS_TO_CG = {1: 1, 2: 2, 4: 2, 8: 4, 16: 4, 32: 128, 128: 128}


def height(knob):
    """The list's visible height, from its knob's length at rest (max(26, floor((H - 6) H / C)))."""
    c = ROW * ROWS
    return max(h for h in range(60, 2000) if math.floor((h - 6) * h / c) == round(knob))


def gestures(rows):
    out, cur = [], None
    for e in rows:
        if e.get("k") != "ev":
            continue
        if e["momentum"] == 0 and e["phase"] in (1, 32):
            cur = {"finger": [e], "mom": []}
            out.append(cur)
        elif cur is not None:
            (cur["mom"] if e["momentum"] else cur["finger"]).append(e)
    return out


def fit(frames):
    """The cubic glide that best fits drawn frames [(t, y)]: its launch v0 (pt/s), start t0, offset
    y0 and rms (pt). A grid over v0 and t0; y0 by least squares."""
    ts, ys = [f[0] for f in frames], [f[1] for f in frames]
    s = 1 if ys[-1] >= ys[0] else -1
    best = None
    for lv in range(400):
        v0 = 200 * 1.012 ** lv
        if v0 > 25000:
            break
        T = K * v0 ** (1 / 3)
        d = v0 * T / 4
        for j in range(-30, 31):
            t0 = ts[0] + j * 0.001 - 0.008
            g = [s * d * (1 - (1 - min(max(t - t0, 0), T) / T) ** 4) for t in ts]
            y0 = sum(y - gg for y, gg in zip(ys, g)) / len(ys)
            e = sum((y - y0 - gg) ** 2 for y, gg in zip(ys, g)) / len(ys)
            if best is None or e < best[0]:
                best = (e, v0, t0, y0)
    e, v0, t0, y0 = best
    return {"v0": v0, "t0": t0, "y0": y0, "rms": e ** 0.5, "sign": s}


def average(events, weight, gap=0.002, reset=0.2):
    """An exponential average of each finger movement's speed (pt/s of content travel), the newest
    weighted `weight`, over the events' own timestamps."""
    anchor, avg, pos = None, None, 0.0
    for e in events:
        pos -= e["dy"]
        if anchor is None:
            anchor = (e["hw"], pos)
            continue
        d = e["hw"] - anchor[0]
        if d < gap:
            continue
        v = (pos - anchor[1]) / d
        avg = v if avg is None or d > reset else weight * v + (1 - weight) * avg
        anchor = (e["hw"], pos)
    return avg or 0.0


def flicks(path):
    rows = []
    for line in open(path):
        try:
            rows.append(json.loads(line))
        except ValueError:
            pass
    fr = [r for r in rows if r.get("k") == "fr"]
    if not fr:
        return []
    bottom = ROW * ROWS - height(fr[0]["knob"][3])
    gs = gestures(rows)
    out = []
    for i, g in enumerate(gs):
        f, m = g["finger"], g["mom"]
        lift = next((e for e in f if e["phase"] in (8, 16)), None)
        if lift is None or not m:
            continue
        moves = [e for e in f if e["phase"] not in (8, 16)]
        if sum(1 for e in moves if e["dy"]) < 3:
            continue
        end = next((e["t"] for e in m if e["momentum"] in (8, 16)), math.inf)
        nxt = gs[i + 1]["finger"][0]["t"] if i + 1 < len(gs) else math.inf
        before = [r for r in fr if r["t"] < m[0]["t"]]
        drawn = []
        for r in fr:
            if not m[0]["t"] - 0.001 <= r["t"] <= min(end, nxt) + 0.001:
                continue
            if drawn and (r["y"] <= 1 or r["y"] >= bottom - 1):
                break  # an end of the list: the stretch is not the glide
            drawn.append((r["ts"], r["y"]))
        ys = [y for _, y in drawn]
        if len(drawn) < 8 or max(ys) - min(ys) < 5 or not before:
            continue
        g_fit = fit(drawn)
        if g_fit["rms"] > 3:
            continue  # not one glide (a second touch, a stretch)
        t0 = f[0]["hw"]
        out.append({
            "events": [{"t": round(e["hw"] - t0, 4), "dx": 0.0, "dy": e["dy"], "phase": NS_TO_CG.get(e["phase"], 2), "momentum": 0} for e in moves]
            + [{"t": round(lift["hw"] - t0, 4), "dx": 0.0, "dy": 0.0, "phase": 4, "momentum": 0}],
            "lift": round(lift["hw"] - t0, 4),
            "native": {"v0": round(g_fit["v0"]), "start": round(g_fit["t0"] - t0, 4), "rms": round(g_fit["rms"], 2),
                       "frames": [[round(t - t0, 4), round((y - before[-1]["y"]) * g_fit["sign"], 1)] for t, y in drawn]},
            "_moves": moves,
        })
    return out


def launch(paths):
    fl = [x for p in paths for x in flicks(p)]
    print(f"{len(fl)} flicks")
    for w in (0.8, 0.5, 0.3, 0.25, 0.2, 0.15, 0.1):
        r = sorted(x["native"]["v0"] / abs(average(x["_moves"], w)) for x in fl)
        n = len(r)
        print(f"weight {w}: native launch / average median {statistics.median(r):.3f}, p10 {r[int(0.1 * (n - 1))]:.3f}, "
              f"p90 {r[int(0.9 * (n - 1))]:.3f}, min {r[0]:.3f}, max {r[-1]:.3f}, sd(log) {statistics.pstdev([math.log(x) for x in r]):.3f}")


def main():
    if sys.argv[1] == "--launch":
        launch(sys.argv[2:])
        return
    fl = [x for p in sys.argv[2:] for x in flicks(p)]
    for x in fl:
        del x["_moves"]
    print(json.dumps({"name": sys.argv[1], "start": 14000.0, "flicks": fl}, separators=(",", ":")))


if __name__ == "__main__":
    main()
