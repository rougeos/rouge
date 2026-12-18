#!/usr/bin/env python3
"""The switch's thumb against its curve, frame by frame (T147).

The thumb travels on 250 ms of cubic-bezier(0.34, 1.4, 0.64, 1) (kit/design/tokens.md, "Motion"),
the same turning on and turning off. Every frame the window draws records the thumb's place (the
backend's frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`); for each
turn, from the keyboard and from the pointer, on the switch without a label and on the one with
one, the thumb's progress (0 where it started, 1 where it rests) is compared with the curve's.

The recorder stamps a frame when it has been drawn, not with the time the renderer sampled its
motion at, so each turn's start is fitted (one offset for the whole turn, between the last still
frame and the first moving one); after that every frame must lie within TOLERANCE of the curve,
the thumb must pass its resting place by the curve's overshoot at both ends, and a turn on and a
turn off must mirror each other. Pressed again mid-flight, the thumb turns back from where it is:
no frame steps further than the curve's fastest speed allows.

    python3 switch_curve.py [--out FILE]   # in the headless session (tests/lib/session.sh)

With --out, every turn's frames and figures are written to FILE as JSON (for plots). Linux only."""
import argparse, json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, SESSION, centre, find, window_rect  # noqa: E402

CURVE = (0.34, 1.4, 0.64, 1.0)
DURATION = 250.0  # ms
# How far a frame may lie from the curve, as a share of the travel (12 px: 0.06 is 0.7 px). The
# frames' stamps are when they were drawn, a few milliseconds after the time their motion was
# sampled at, and not by the same amount every frame.
TOLERANCE = 0.06

failures = []


def check(name, ok, seen):
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)
    if not ok:
        failures.append(name)


def bezier(t, p=CURVE):
    """The curve's progress at time share `t` (0..1), as CSS evaluates cubic-bezier()."""
    x1, y1, x2, y2 = p
    if t <= 0:
        return 0.0
    if t >= 1:
        return 1.0
    bx = lambda s: 3 * (1 - s) ** 2 * s * x1 + 3 * (1 - s) * s * s * x2 + s ** 3
    by = lambda s: 3 * (1 - s) ** 2 * s * y1 + 3 * (1 - s) * s * s * y2 + s ** 3
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if bx(mid) < t:
            lo = mid
        else:
            hi = mid
    return by((lo + hi) / 2)


def curve_at(ms):
    return bezier(ms / DURATION)


PEAK = max((curve_at(i / 4), i / 4) for i in range(int(DURATION * 4) + 1))  # (progress, ms)
SPEED = max(abs(curve_at(i + 1) - curve_at(i)) for i in range(int(DURATION)))  # per ms, at most


def send(cmd):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(cmd + "\n")


def key_space():
    subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", "space"], check=True, timeout=10)


def record(a, act, settle=0.7):
    a.inspect.idle(5)
    time.sleep(0.5)
    a.inspect.call("lists", record=True)
    time.sleep(0.1)
    act()
    time.sleep(settle)
    return a.inspect.call("lists", record=False)


def xs(run, thumb):
    """(time ms, thumb x) per drawn frame."""
    out = []
    for f in run.get("drawn") or []:
        n = f["nodes"].get(thumb)
        if n and n.get("rect"):
            out.append((f["at"], n["rect"][0]))
    return out


def turn(fr):
    """One turn's frames as (ms since the last still frame, progress), and its two ends."""
    x0, x1 = fr[0][1], fr[-1][1]
    if abs(x1 - x0) < 1:
        return None
    first = next(i for i, (_, x) in enumerate(fr) if abs(x - x0) > 0.01)
    t0 = fr[max(first - 1, 0)][0]
    return [(t - t0, (x - x0) / (x1 - x0)) for t, x in fr[max(first - 1, 0):]], x0, x1


def figures(pts):
    """Time to 50% and 90% (interpolated), the peak and when, the last frame short of rest."""
    def reach(k):
        for (ta, pa), (tb, pb) in zip(pts, pts[1:]):
            if pa < k <= pb:
                return round(ta + (tb - ta) * (k - pa) / (pb - pa), 1)
        return None
    peak = max(pts, key=lambda p: p[1])
    moving = [t for t, p in pts if abs(p - 1) > 0.01]
    return {"t50": reach(0.5), "t90": reach(0.9), "peak": round(peak[1], 4), "peak_at": round(peak[0], 1),
            "settled_at": round(max(moving), 1) if moving else 0, "frames": len(pts)}


def fit(pts):
    """The start (ms after the last still frame was stamped) that puts the frames nearest the
    curve, and the largest distance left. The motion starts after the last still frame was drawn
    (5 ms of slack) and before the first moving one was: so a curve that starts slowly (a
    spring's) cannot be passed off as the right curve started later."""
    best = None
    first = pts[1][0] if len(pts) > 1 else 0
    for k in range(-10, int(first * 2) + 1):
        off = k / 2
        err = max(abs(p - curve_at(t - off)) for t, p in pts)
        if best is None or err < best[1]:
            best = (off, err)
    return best


def turns(a, target, thumb, how, n=2):
    """Turns the switch `n` times by `how` ("key" or "pointer"): each turn's frames, ends and
    figures."""
    out = []
    for i in range(n):
        if how == "key":
            a.action(target if target == "switch" else "switch-l", "focus")
            act = key_space
        else:
            act = lambda: (send("down"), time.sleep(0.03), send("up"))
        run = record(a, act)
        fr = xs(run, thumb)
        t = turn(fr) if fr else None
        if not t:
            out.append({"how": how, "frames": len(fr), "error": "the thumb did not move"})
            continue
        pts, x0, x1 = t
        off, err = fit(pts)
        out.append({"how": how, "dir": "on" if x1 > x0 else "off", "from": x0, "to": x1, "points": [[round(t, 2), round(p, 4)] for t, p in pts],
                    **figures(pts), "fit_offset": off, "fit_error": round(err, 4)})
    return out


def interrupted(a, thumb, gap):
    """Pressed again `gap` ms after the first press: the largest step between two frames, as a
    share of the travel per ms, and where the thumb turned back."""
    def act():
        send("down"); time.sleep(0.02); send("up")
        time.sleep(gap / 1000)
        send("down"); time.sleep(0.02); send("up")
    fr = xs(record(a, act, 0.9), thumb)
    if len(fr) < 3:
        return {"frames": len(fr)}
    lo, hi = min(x for _, x in fr), max(x for _, x in fr)
    travel = 12.0
    # Two frames drawn are a frame period apart in the motion they show, even when the first was
    # stamped late and the next promptly: a step is judged over at least the usual gap.
    gaps = sorted(tb - ta for (ta, _), (tb, _) in zip(fr, fr[1:]))
    period = gaps[len(gaps) // 2]
    steps = [abs(xb - xa) / travel / max(tb - ta, period) for (ta, xa), (tb, xb) in zip(fr, fr[1:])]
    return {"frames": len(fr), "max_step_per_ms": round(max(steps), 5), "span": [lo, hi], "start": fr[0][1], "end": fr[-1][1],
            "points": [[round(t - fr[0][0], 1), x] for t, x in fr]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out")
    ap.add_argument("--measure", action="store_true", help="print the figures only; judge nothing")
    args = ap.parse_args()
    bundle = os.path.join(HERE, "app", "dist", "app.mjs")
    a = App(bundle=bundle, size="720x960", env={"KIT_WATCH_DRAWN": "switch-thumb,switch-l-thumb"})
    result = {"curve": CURVE, "duration": DURATION, "peak": PEAK, "runs": {}}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        for target, thumb in (("switch", "switch-thumb"), ("switch-l", "switch-l-thumb")):
            if target == "switch":
                x, y = centre(a, "switch")
            else:  # on the label's text, part of the switch's target
                b, o = find(a.tree(), "switch-l")["bounds"], window_rect(a.p.pid)
                x, y = o["x"] + b[0] + 12, o["y"] + b[1] + b[3] / 2
            send(f"move {int(x)} {int(y)}")
            time.sleep(0.3)
            rs = turns(a, target, thumb, "key") + turns(a, target, thumb, "pointer")
            gaps = {g: interrupted(a, thumb, g) for g in (60, 120)}
            result["runs"][target] = {"turns": rs, "interrupted": gaps}
            for r in rs:
                print(json.dumps({k: v for k, v in r.items() if k != "points"}), flush=True)
            for g, r in gaps.items():
                print(json.dumps({"interrupted": g, **{k: v for k, v in r.items() if k != "points"}}), flush=True)
            if args.measure:
                continue
            for r in rs:
                name = f"{target}.curve.{r.get('how')}-{r.get('dir', '?')}"
                ok = "error" not in r and r["fit_error"] <= TOLERANCE and abs(r["peak"] - PEAK[0]) <= 0.03
                check(name, ok, {k: v for k, v in r.items() if k != "points"})
            # Mirrored: a turn on and a turn off, each as progress from its own start, the same
            # within the tolerance at every frame of either (the other read on the curve between
            # its frames).
            for how in ("key", "pointer"):
                on = next((r for r in rs if r.get("how") == how and r.get("dir") == "on"), None)
                off = next((r for r in rs if r.get("how") == how and r.get("dir") == "off"), None)
                ok = bool(on and off)
                worst = None
                if ok:
                    def at(pts, t):
                        for (ta, pa), (tb, pb) in zip(pts, pts[1:]):
                            if ta <= t <= tb:
                                return pa + (pb - pa) * (t - ta) / max(tb - ta, 1e-6)
                        return pts[-1][1] if t > pts[-1][0] else 0.0
                    po = [(t - on["fit_offset"], p) for t, p in on["points"]]
                    pf = [(t - off["fit_offset"], p) for t, p in off["points"]]
                    worst = max(max(abs(p - at(pf, t)) for t, p in po), max(abs(p - at(po, t)) for t, p in pf))
                    ok = worst <= 2 * TOLERANCE
                check(f"{target}.curve.mirrored-{how}", ok, {"worst": worst})
            for g, r in gaps.items():
                ok = r.get("frames", 0) >= 8 and r["max_step_per_ms"] <= 1.6 * SPEED + 0.5 / 12 / 8
                check(f"{target}.curve.interrupted-{g}", ok, {**{k: v for k, v in r.items() if k != "points"}, "curve_speed": round(SPEED, 5)})
    finally:
        a.stop()
    if args.out:
        with open(args.out, "w") as f:
            json.dump(result, f)
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
