# Turns a scroll recording (KIT_SCROLL_RECORD; crates/backend-rune/src/scroll_record.rs) into
# numbers, gesture by gesture, and replays each gesture's finger events through our physics for a
# like-for-like comparison with what the platform did with the same fingers.
#
#   python3 tests/bench/scroll_analyze.py RECORDING.jsonl [--replay TRACE_BIN] [--json OUT]
#
# A gesture is one finger sequence (began .. ended) and the momentum that follows it. Per gesture:
# - latency: from the system's timestamp of an event (macOS: `hw`) to its arrival on the window's
#   thread, and to the first drawn frame after it (median and worst);
# - the finger: travel, duration, and speed over its last 50 ms (by the system's timestamps);
# - the glide after the fingers lift: distance and duration, as drawn in the list that had the
#   pointer; and the system's own momentum for the same lift (macOS: the momentum events it sent,
#   summed), which is what the platform's scrolling follows;
# - the edges: the deepest stretch past an end and how long the return took;
# - frames: presented against due at the display's own rate (the recorder's enc and pr lines),
#   the longest gap between two presented frames, frames skipped and frames the system dropped.
# With --replay (the scroll_trace example), the finger events are replayed through our physics
# headless, so a gesture done in the platform's list can be compared with ours for the same fingers
# (a gesture done in the system-glide mode, the platform's glide with our edges, is replayed in that
# mode, its momentum events included).
import json, math, os, subprocess, sys, tempfile


def load(path):
    evs, frs, modes = [], [], []
    global ENC, PR
    ENC, PR = [], {}
    for line in open(path):
        try:
            r = json.loads(line)
        except Exception:
            continue
        {"ev": evs, "fr": frs, "mode": modes, "enc": ENC}.get(r.get("k"), []).append(r)
        if r.get("k") == "pr":
            PR[r["seq"]] = r["t"]
    return evs, frs, modes


def presented(t0, t1):
    """Frames presented against frames due at the display's rate while the list moved (t0..t1),
    from the recorder's enc and pr lines: due counts the display's refreshes, presented the drawn
    frames that reached the screen, skipped the frames the window ended without drawing."""
    enc = [e for e in ENC if t0 <= e["t"] <= t1]
    if not enc:
        return None
    # The display's rate as each frame ran (a window moved between displays changes it; the
    # first frames of a window can carry a rate read before it is on screen): all of them, and
    # the one most frames ran at.
    rates = {}
    for e in enc:
        if e.get("hz"):
            rates[round(e["hz"])] = rates.get(round(e["hz"]), 0) + 1
    hz = max(rates, key=rates.get) if rates else None
    drawn = [e for e in enc if e["outcome"] == "drawn"]
    shown = sorted(PR[e["seq"]] for e in drawn if PR.get(e["seq"]) is not None)
    out = {"hz": hz, "rates": rates, "drawn": len(drawn), "presented": len(shown),
           "skipped": sum(1 for e in enc if e["outcome"] == "skipped"),
           "no_present_time": sum(1 for e in drawn if e["seq"] in PR and PR[e["seq"]] is None)}
    # Present times where the system gives them; else when each frame was ended (a virtual
    # machine's display gives none), which says less about what reached the screen.
    times, basis = (shown, "presented") if len(shown) >= 2 else (sorted(e["t"] for e in drawn), "ended")
    if not hz or len(times) < 2:
        return out
    gaps = [b - a for a, b in zip(times, times[1:])]
    out.update({"basis": basis, "due": round((times[-1] - times[0]) * hz) + 1, "longest_gap_ms": round(max(gaps) * 1000, 1)})
    return out


def gestures(evs):
    out, cur = [], None
    for e in evs:
        if e.get("unit") != "pt":
            continue
        if not e["os_momentum"] and e["phase"] == "began":
            cur = {"finger": [e], "momentum": []}
            out.append(cur)
        elif cur is not None:
            (cur["momentum"] if e["os_momentum"] else cur["finger"]).append(e)
    return out


def med(xs):
    xs = sorted(xs)
    return round(xs[len(xs) // 2], 1) if xs else None


def key_of(g, frs):
    """The scroll area that moved during the gesture (the one under the pointer)."""
    t0, t1 = g["finger"][0]["t"], g["finger"][-1]["t"] + 0.05
    moved = {}
    prev = None
    for f in frs:
        if t0 <= f["t"] <= t1 and prev:
            for k, v in f["y"].items():
                if k in prev["y"] and v != prev["y"][k]:
                    moved[k] = moved.get(k, 0) + abs(v - prev["y"][k])
        prev = f
    return max(moved, key=moved.get) if moved else None


def analyze(g, frs, nxt_t):
    fin = g["finger"]
    hw = lambda e: e.get("hw", e["t"])
    lat_arrive = [(e["t"] - e["hw"]) * 1000 for e in fin if "hw" in e]
    lat_draw = []
    for e in fin[1:]:
        if e["dy"] == 0:
            continue
        f = next((f for f in frs if f["t"] >= e["t"]), None)
        if f:
            lat_draw.append((f["t"] - hw(e)) * 1000)
    moves = [e for e in fin if e["dy"] != 0]
    end = fin[-1]
    tail = [e for e in moves if hw(end) - hw(e) <= 0.05]
    speed = None
    if len(tail) >= 2:
        span = hw(tail[-1]) - hw(tail[0])
        speed = sum(e["dy"] for e in tail[1:]) / span if span > 0 else None
    key = key_of(g, frs)
    glide = None
    if key:
        after = [f for f in frs if hw(end) <= f["t"] < nxt_t and key in f["y"]]
        before = [f for f in frs if f["t"] <= end["t"] and key in f["y"]]
        if before and after:
            y0 = before[-1]["y"][key]
            moving = [f for f in after if abs(f["y"][key] - y0) > 0.01]
            last = moving[-1] if moving else after[0]
            ys = [f["y"][key] for f in after]
            glide = {"distance": round(last["y"][key] - y0, 1), "duration": round(last["t"] - end["t"], 3),
                     "stretch": round(max([0.0] + [-y for y in ys]), 1)}
    mom = g["momentum"]
    os_glide = {"distance": round(-sum(e.get("ns_dy", e["dy"]) for e in mom), 1),
                "duration": round(hw(mom[-1]) - hw(end), 3)} if mom else None
    return {
        "key": key, "events": len(fin), "momentum_events": len(mom),
        "finger": {"travel": round(-sum(e["dy"] for e in fin), 1), "duration": round(hw(end) - hw(fin[0]), 3),
                   "speed_at_lift": round(-speed, 1) if speed is not None else None},
        "latency_ms": {"to_thread_median": med(lat_arrive), "to_thread_worst": round(max(lat_arrive), 1) if lat_arrive else None,
                       "to_frame_median": med(lat_draw), "to_frame_worst": round(max(lat_draw), 1) if lat_draw else None},
        "glide_drawn": glide, "glide_system": os_glide,
        "frames": presented(hw(fin[0]), (last["t"] if glide and key else end["t"]) if key else end["t"]),
    }


def replay(g, trace_bin, start, mode=None):
    """Our physics, headless, for the same finger events (positive offsets downwards). A gesture
    done in the system-glide mode is replayed in that mode, with the system's momentum events."""
    hw = lambda e: e.get("hw", e["t"])
    t0 = hw(g["finger"][0])
    code = {"began": 1, "moved": 2, "ended": 4}
    events = [{"t": hw(e) - t0, "dy": e["dy"], "phase": code.get(e["phase"], 2), "momentum": 0} for e in g["finger"]]
    if mode == "system-glide":
        mcode = {"began": 1, "moved": 2, "ended": 3}  # CGMomentumPhase
        events += [{"t": hw(e) - t0, "dy": e["dy"], "phase": 0, "momentum": mcode.get(e["phase"], 2)} for e in g["momentum"]]
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump({"name": "replay", "start": start, "events": events}, f)
    env = dict(os.environ, SCROLL_PHYSICS="classic", SCROLL_MODE=mode or "own")
    out = subprocess.run([trace_bin, f.name, "120"], env=env, capture_output=True, text=True)
    os.unlink(f.name)
    s = json.loads(out.stdout)["samples"]
    lift = 0.1 + max(e["t"] for e in events if e["momentum"] == 0)
    at_lift = next((y for t, y in s if t >= lift), s[-1][1])
    moving = [t for (t, y), (t2, y2) in zip(s, s[1:]) if t >= lift and abs(y2 - y) > 0.01]
    return {"distance": round(s[-1][1] - at_lift, 1), "duration": round((moving[-1] - lift) if moving else 0, 3),
            "stretch": round(max([0.0] + [-y for t, y in s]), 1)}


def main():
    path = sys.argv[1]
    trace_bin = sys.argv[sys.argv.index("--replay") + 1] if "--replay" in sys.argv else None
    evs, frs, modes = load(path)
    gs = gestures(evs)
    report = []
    for i, g in enumerate(gs):
        nxt = gs[i + 1]["finger"][0]["t"] if i + 1 < len(gs) else float("inf")
        r = analyze(g, frs, nxt)
        r["mode"] = g["finger"][0].get("mode")
        if trace_bin and r["key"]:
            before = [f for f in frs if f["t"] <= g["finger"][0]["t"] and r["key"] in f["y"]]
            r["glide_ours_replayed"] = replay(g, trace_bin, before[-1]["y"][r["key"]] if before else 0.0, r["mode"])
        report.append(r)
        print(json.dumps({"gesture": i, **r}))
    if "--json" in sys.argv:
        json.dump(report, open(sys.argv[sys.argv.index("--json") + 1], "w"), indent=1)


main()
