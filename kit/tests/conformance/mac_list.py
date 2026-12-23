"""Our scrolling, with a native Mac list's physics (`ScrollPhysics::MacList`, the default on every
platform), against the formulas it is made from (kit/docs/scrolling.md, "As a native Mac list"),
headless: each gesture goes through crates/backend-rune/examples/scroll_trace.rs at 1000 frames a
second, and every frame is compared with what the formulas give for the same finger events.

- Flicks (tests/data/scroll-mac-list, the finger events of real flicks, 300 to 11,000 pt/s, and
  one far past the speed limit): the launch (the default one, fitted on a native list; T080) is
  the 0.2-weighted average of the finger's speed
  over the movements the renderer saw (movements under 2 ms apart counted with the next, a pause
  over 0.2 s starting over, at most 20,000 pt/s); from there the glide is
  v0 (1 - t/T)^3 with T = 0.063 v0^(1/3). Every frame from the lift to T and a little after
  must be within half a point of it (the start aligned within two frames), and the rest within
  half a point of v0 T / 4.
- Pulls past the top, held, in lists 300, 600 and 900 points tall: the stretch must be
  0.075 x / (1 + 0.075 x / H) within 0.05 pt, and floor to what AppKit drew (17, 33, 89; 77; 94).
- Returns from those pulls, lifted after a still hold: s0 e^(-12.5 t), every frame within half a
  point.
- A glide into the top: its stretch peaks at 0.31 u / (12.5 e) = 0.00912 u, u the glide's speed
  at the edge, within half a point, and comes back to the edge.
"""
import glob
import json
import math
import os
import subprocess
import tempfile

K = 0.063
C = 0.075
W, MIN_GAP, RESET = 0.2, 0.002, 0.2  # the default launch (GlideLaunch::Native)
MAX = 20000.0
RATE, CARRY = 12.5, 0.31
FPS = 1000
LEAD = 0.1  # scroll_trace posts the first event 0.1 s into its trace
HOLD = 0.10  # fingers still this long before lifting: no glide (the renderer's FLING_HOLD)
RING = 16


def trace(tool, g, view_h=600, fps=FPS):
    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
        json.dump(g, f)
    try:
        r = subprocess.run([tool, f.name, str(fps)], capture_output=True, text=True, timeout=120,
                           env=dict(os.environ, SCROLL_VIEW_H=str(view_h)))
    finally:
        os.unlink(f.name)
    return json.loads(r.stdout)["samples"]


def fed(events, fps=FPS):
    """The trace's clock when each event is fed (the frame before it is drawn), as scroll_trace
    walks them."""
    dt, t, i, out = 1.0 / fps, 0.0, 0, []
    while i < len(events):
        t += dt
        while i < len(events) and LEAD + events[i]["t"] <= t:
            out.append(t - dt)
            i += 1
    return out


def sgn(x):
    return (x > 0) - (x < 0)


class Track:
    """The finger's recent movements as the renderer keeps them (its VelocityTrack): at most
    RING samples, started over after a pause of HOLD, and cut back to the turning point once the
    finger has come back 6 points the other way."""

    def __init__(self, at, pos, d):
        self.s, self.peak, self.age, self.dir = [(at, pos)], pos, 1 if d else 0, d

    def record(self, at, delta, pos):
        last = self.s[-1][0]
        if at < last - 1e-9:
            return
        if at - last >= HOLD:
            self.__init__(at, pos, sgn(delta))
            return
        same, pullback = at - last <= 1e-9, False
        if self.dir == 0:
            if sgn(delta):
                self.dir, self.peak, self.age = sgn(delta), pos, 1
        else:
            shift = (pos - self.peak) * self.dir
            if shift >= 0:
                self.peak, self.age = pos, 1
            elif -shift >= 6:
                self.s = self.s[-max(1, min(self.age, len(self.s))):]
                self.dir, self.peak, self.age = -self.dir, pos, 1
            else:
                pullback = True
        if same:
            self.s[-1] = (self.s[-1][0], pos)
        else:
            self.s = (self.s + [(at, pos)])[-RING:]
            if pullback:
                self.age = min(self.age + 1, len(self.s))


def launch(events, fps=FPS):
    """The release speed (pt/s, finger travel) and lift time the formulas give for `events`: the
    samples the renderer keeps (`Track`: the touch's start, then each movement), averaged as
    documented."""
    times = fed(events, fps)
    armed, track, pos, lift = None, None, 0.0, None
    for e, at in zip(events, times):
        if e["phase"] in (128, 1) and armed is None and track is None:
            armed = at
        if e.get("dy"):
            pos += e["dy"]
            if track is None:
                if armed is not None and at - armed > 1e-9:
                    track = Track(armed, 0.0, 0)
                    track.record(at, e["dy"], pos)
                else:
                    track = Track(at, pos, sgn(e["dy"]))
            else:
                track.record(at, e["dy"], pos)
        if e["phase"] in (4, 8):
            lift = at
            break
    samples = track.s if track else []
    if lift is None or len(samples) < 2 or lift - samples[-1][0] >= HOLD:
        return 0.0, lift
    anchor, avg = None, None
    for t, x in samples:
        if anchor is None:
            anchor = (t, x)
            continue
        d = t - anchor[0]
        if d < MIN_GAP:
            continue
        v = (x - anchor[1]) / d
        avg = v if avg is None or d > RESET else W * v + (1 - W) * avg
        anchor = (t, x)
    v = avg or 0.0
    return (0.0 if abs(v) < 40 else max(-MAX, min(MAX, v))), lift


def glide_pos(v0, t):
    """Distance covered t seconds into the cubic glide from v0 (>= 0)."""
    T = K * v0 ** (1 / 3)
    t = min(max(t, 0.0), T)
    return v0 * T / 4 * (1 - (1 - t / T) ** 4)


def at(samples, t):
    for i in range(1, len(samples)):
        if samples[i][0] >= t:
            (t0, y0), (t1, y1) = samples[i - 1], samples[i]
            return y0 + (y1 - y0) * (t - t0) / (t1 - t0) if t1 > t0 else y1
    return samples[-1][1]


def worst_aligned(samples, t_from, t_to, want, shifts=2):
    """The smallest, over start shifts of up to `shifts` frames, of the largest |ours - want(t)|
    on the frames from t_from to t_to; and the shift."""
    best = None
    for k in range(-shifts, shifts + 1):
        s = k / FPS
        worst = max((abs(y - want(t - s)) for t, y in samples if t_from <= t <= t_to), default=0.0)
        if best is None or worst < best[0]:
            best = (worst, k)
    return best


def flicks(tool, kit):
    out = {}
    paths = sorted(glob.glob(os.path.join(kit, "tests", "data", "scroll-mac-list", "*.json")))
    fast = {"name": "past-the-limit", "start": 14000,
            "events": [{"t": 0.0, "dx": 0, "dy": 0, "phase": 1, "momentum": 0}]
            + [{"t": 0.008 * (i + 1), "dx": 0, "dy": -300, "phase": 2, "momentum": 0} for i in range(6)]
            + [{"t": 0.056, "dx": 0, "dy": 0, "phase": 4, "momentum": 0}]}
    for g in [json.load(open(p)) for p in paths] + [fast]:
        s = trace(tool, g)
        v, lift = launch(g["events"])
        t_lift = lift  # the frame the lift is fed in already takes the glide's first step
        # Movements fed in the lift's frame (the lifting event's own, or one sent with it) land
        # in that frame too, before the glide.
        y_lift = at(s, t_lift) - sum(e.get("dy", 0) for e, f in zip(g["events"], fed(g["events"])) if f == lift)
        sign = -1.0 if v > 0 else 1.0  # finger travel down moves the content toward the top
        T = K * abs(v) ** (1 / 3)
        worst, k = worst_aligned(s, t_lift + 1.0 / FPS, t_lift + T + 0.05, lambda t: y_lift + sign * glide_pos(abs(v), t - t_lift))
        rest = s[-1][1] - y_lift
        want_rest = sign * abs(v) * T / 4
        out[g["name"]] = {"launch": round(v, 1), "T": round(T, 3), "worst": round(worst, 3), "shift_frames": k,
                          "rest": round(rest, 2), "want_rest": round(want_rest, 2),
                          "ok": worst <= 0.5 and abs(rest - want_rest) <= 0.5}
    return out


def pull(h, x, lift=False):
    """A pull of x points past the top of a list h points tall, 20 points per event every 8 ms,
    held 0.3 s, then (lift) let go."""
    n = max(1, round(x / 20))
    ev = [{"t": 0.0, "dx": 0, "dy": 0, "phase": 1, "momentum": 0}]
    ev += [{"t": 0.008 * (i + 1), "dx": 0, "dy": x / n, "phase": 2, "momentum": 0} for i in range(n)]
    t_hold = 0.008 * n + 0.3
    if lift:
        ev.append({"t": t_hold, "dx": 0, "dy": 0, "phase": 4, "momentum": 0})
    return {"name": f"pull-{h}-{x}", "start": 0, "events": ev}, LEAD + t_hold


def stretch(x, h):
    return C * x / (1 + C * x / h)


def pulls(tool):
    out = {}
    for h, x, appkit in ((600, 240, 17), (600, 480, 33), (600, 1400, 89), (300, 1400, 77), (900, 1400, 94)):
        g, t_hold = pull(h, x)
        s = trace(tool, g, view_h=h)
        ours = -at(s, t_hold - 0.01)
        want = stretch(x, h)
        out[f"{h}/{x}"] = {"ours": round(ours, 3), "formula": round(want, 3), "appkit": appkit,
                           "ok": abs(ours - want) <= 0.05 and math.floor(ours) == appkit}
    return out


def returns(tool):
    out = {}
    for x in (240, 480):
        g, t_lift = pull(600, x, lift=True)
        s = trace(tool, g)
        s0 = -at(s, t_lift - 0.01)
        worst, k = worst_aligned(s, t_lift, t_lift + 0.6, lambda t: -s0 * math.exp(-RATE * max(0.0, t - t_lift)))
        out[f"from {round(s0, 1)}"] = {"worst": round(worst, 3), "shift_frames": k, "end": round(s[-1][1], 3),
                                      "ok": worst <= 0.5 and abs(s[-1][1]) <= 0.01}
    return out


def into_end(tool):
    # 3000 pt/s toward the top from 400 points down.
    ev = [{"t": 0.0, "dx": 0, "dy": 0, "phase": 1, "momentum": 0}]
    ev += [{"t": 0.008 * (i + 1), "dx": 0, "dy": 24, "phase": 2, "momentum": 0} for i in range(10)]
    ev.append({"t": 0.08 + 0.002, "dx": 0, "dy": 0, "phase": 4, "momentum": 0})
    g = {"name": "into-top", "start": 400, "events": ev}
    s = trace(tool, g)
    v, lift = launch(ev)
    y_lift = at(s, lift)
    u0 = abs(v) ** (1 / 3)
    left = u0 ** 4 - 4 * y_lift / K
    u_edge = left ** 0.25 if left > 0 else 0.0
    v_edge = min(u_edge ** 3, MAX)
    peak_want = CARRY * v_edge / (RATE * math.e)
    peak = -min(y for _, y in s)
    return {"launch": round(v, 1), "speed_at_edge": round(v_edge, 1), "peak": round(peak, 2), "want": round(peak_want, 2),
            "end": round(s[-1][1], 3), "ok": abs(peak - peak_want) <= 0.5 and abs(s[-1][1]) <= 0.01}


def drawn(check):
    """`scroll.mac-list.drawn`, on Linux in the canvas: the "Glide and stretch" entry's lists
    driven with compositor input, their offsets read from where their rows are drawn. The pull
    is read against itself (the finger's travel past the edge is not known): the same swipe
    held past the top of the long list and of the short one (196 points tall), the long list's
    stretch giving the finger travel, and the short list's must be the native formula for that
    travel and its own height (within 10%; a stretch that ignored the height would be 15 to 20%
    deeper there). A flick down the long list must glide on the cubic: with the distance it
    covers d, its duration is T = 0.063^(3/4) (4 d)^(1/4), and the drawn path (read every 50 to
    60 ms) must keep within 3% of d (rms) of d (1 - (1 - t/T)^4) (the start aligned to the best
    fit; a start after the lift still tests the shape, since any later part of the glide is the
    same curve from a lower speed), its last visible move no later than T and a frame or two. A
    flick that runs into the end of the list is retried smaller."""
    import signal
    import time

    import scroll_bar
    from kitapp import pointer
    c = scroll_bar.Canvas(os.path.join(scroll_bar.RUN, "mac-list"))
    out = {}
    try:
        c.open("Glide and stretch", ["scroll-long", "scroll-short"])
        time.sleep(0.5)
        deepest = {}
        for list_id in ("scroll-long", "scroll-short"):
            b = c.node(list_id)["bounds"]
            pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
            time.sleep(0.3)
            calib = -(scroll_bar.offset(c, list_id, 0) or 0)
            start, d = time.monotonic(), 0.0
            pointer("swipe", -120, 8, 16, 300)
            while time.monotonic() - start < 0.5:
                d = max(d, abs(scroll_bar.offset(c, list_id, calib) or 0.0))
            deepest[list_id] = (d, b[3])
            time.sleep(1.0)
        (a, h_long), (ds, h) = deepest["scroll-long"], deepest["scroll-short"]
        x = a / (C * (1 - a / h_long)) if a < h_long else float("inf")
        want = stretch(x, h)
        out["pull"] = {"long": round(a, 1), "long_height": h_long, "travel": round(x, 1), "short": round(ds, 1), "want": round(want, 1), "short_height": h}
        pull_ok = a > 5 and abs(ds - want) <= 0.1 * want

        # A flick down from the top, small enough to stop before the end; a stronger one that
        # reaches the end (the compositor's timing varies) is retried smaller.
        b = c.node("scroll-long")["bounds"]
        end = 60 * scroll_bar.ROW - b[3]
        pointer("move", *c.screen(b, b[2] / 2, b[3] / 2))
        time.sleep(0.3)
        calib = -(scroll_bar.offset(c, "scroll-long", 0) or 0)
        for dy in (int(os.environ.get("KIT_MAC_LIST_FLICK", "36")), 24, 12):
            t0 = time.monotonic()
            pointer("swipe", dy, 6, 8)
            path = []
            while time.monotonic() - t0 < 2.5:
                o = scroll_bar.offset(c, "scroll-long", calib)
                if o is not None:
                    path.append((time.monotonic() - t0, o))
            out.setdefault("attempts", []).append({"swipe": dy, "samples": len(path), "from": path[0][1] if path else None, "to": path[-1][1] if path else None})
            if path and path[-1][1] < end - 2:
                break
            pointer("swipe", -720, 10, 8)
            time.sleep(3.0)
        moved = [p for i, p in enumerate(path) if i and abs(p[1] - path[i - 1][1]) >= 0.5]
        glide_ok, fit = False, None
        if len(moved) > 5:
            y_end, best = path[-1][1], None
            for j in range(0, 41):  # the lift: within 0.2 s of sending the swipe
                tl = j * 0.005
                y_l = at(path, tl)
                d = y_end - y_l
                if d <= 1:
                    continue
                T = K ** 0.75 * (4 * d) ** 0.25
                errs = [abs(y - (y_l + d * (1 - (1 - min(max(t - tl, 0), T) / T) ** 4))) for t, y in path if t >= tl]
                rms = (sum(e * e for e in errs) / len(errs)) ** 0.5
                if best is None or rms < best[0]:
                    best = (rms, tl, d, T)
            if best:
                rms, tl, d, T = best
                last = moved[-1][0] - tl
                fit = {"path": [round(path[0][1], 1), round(path[-1][1], 1)], "distance": round(d, 1), "T": round(T, 3), "rms": round(rms, 2), "last_move": round(last, 3), "lift": round(tl, 3), "samples": len(path)}
                glide_ok = rms <= 0.03 * d and last <= T + 0.04
        out["flick"] = fit
        check("scroll.mac-list.drawn", pull_ok and glide_ok, out)
    finally:
        os.killpg(c.p.pid, signal.SIGTERM)
        c.p.wait(10)


def run(check, tool, kit):
    for name, res in flicks(tool, kit).items():
        check(f"scroll.mac-list.flick.{name}", res.pop("ok"), res)
    for name, res in pulls(tool).items():
        check(f"scroll.mac-list.pull.{name}", res.pop("ok"), res)
    for name, res in returns(tool).items():
        check(f"scroll.mac-list.return.{name}", res.pop("ok"), res)
    res = into_end(tool)
    check("scroll.mac-list.into-top", res.pop("ok"), res)
