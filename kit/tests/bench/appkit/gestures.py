#!/usr/bin/env python3
"""The acceptance gestures, written as gplay files into OUTDIR. Finger events at 120 Hz (a
trackpad's rate); dy > 0 moves content towards the top. Each file also says where it starts
("start": "top" or a scroll offset the runner sets first by a slow drag) and which list.
Momentum (where a gesture has it) is synthetic: an exponential decay at 60 Hz. AppKit follows
the momentum it is sent, so only the owner's recordings say what the system's own glide is."""
import json, os, sys

out = sys.argv[1]
os.makedirs(out, exist_ok=True)
DT = 1 / 120


class G:
    def __init__(self):
        self.ev, self.t = [], 0.0

    def add(self, dx=0.0, dy=0.0, phase=0, momentum=0, dt=DT, **kw):
        self.ev.append(dict(t=round(self.t, 4), dx=dx, dy=dy, phase=phase, momentum=momentum, **kw)); self.t += dt

    def wait(self, s):
        self.t += s

    def finger(self, deltas, hold=0.0, lift=True):
        """deltas: [(dx, dy)] per 1/120 s; hold: still fingers before lifting."""
        self.add(phase=128)
        for i, (dx, dy) in enumerate(deltas):
            self.add(dx, dy, 1 if i == 0 else 2)
        # Still fingers send nothing (a trackpad's events stop while nothing moves).
        self.wait(hold)
        if lift:
            self.add(phase=4)

    def momentum(self, vx, vy, decay=0.95, until=0.5, stop_after=None):
        """vx, vy: points per 1/60 s at lift; stop_after: seconds, then end (a touch stops it)."""
        self.wait(0.012); k = 0; t0 = self.t
        while max(abs(vx), abs(vy)) >= until and (stop_after is None or self.t - t0 < stop_after):
            self.add(round(vx), round(vy), 0, 1 if k == 0 else 2, dt=1 / 60); vx *= decay; vy *= decay; k += 1
        self.add(momentum=3, dt=1 / 60)


def whole(vals):
    """Whole points, the error carried (a posted event's point delta is an integer)."""
    out, acc, sent = [], 0.0, 0
    for v in vals:
        acc += v; k = round(acc) - sent; sent += k; out.append(k)
    return out


def ramp(total, speed, axis="y"):
    """A move of `total` points at `speed` pt/s, eased in over 50 ms, in whole points."""
    per = speed * DT; n = max(1, round(abs(total) / per)); d = total / n
    out = [d * min(1, (i + 1) / 6) for i in range(n)]
    out[-1] += total - sum(out)
    out = whole(out)
    return [(v, 0) if axis == "x" else (0, v) for v in out]


def save(name, g, start="top", layout="vertical", at="list"):
    json.dump(dict(name=name, start=start, layout=layout, at=at, events=g.ev), open(os.path.join(out, name + ".json"), "w"))


g = G(); g.finger(ramp(-300, 150), hold=0.3); save("slow-drag", g)
g = G(); g.finger(ramp(-600, 1500), hold=0.25); save("fast-drag", g)
g = G(); g.finger(ramp(-160, 2000)); g.momentum(0, -33); save("flick-glide", g)
g = G(); g.finger(ramp(-120, 3000)); g.momentum(0, -50); save("flick-glide-fast", g)
g = G(); g.finger(ramp(240, 2400)); g.momentum(0, 40); save("flick-into-top", g, start=1500)
# The same flick with room to glide out: how far AppKit takes it.
g = G(); g.finger(ramp(240, 2400)); g.momentum(0, 40); save("flick-far", g, start=3000)
# The same flick nearer the top: the momentum it is sent reaches the top (the platform's glide
# with our edges turns it into our stretch there).
g = G(); g.finger(ramp(240, 2400)); g.momentum(0, 40); save("flick-near-top", g, start=900)
g = G(); g.finger(ramp(240, 240), hold=0.3); save("drag-past-top", g)
g = G(); g.finger(ramp(120, 240), hold=0.1); g.wait(0.12); g.finger(ramp(60, 240), hold=0.2); save("regrab-bounce", g)
g = G(); g.finger(ramp(-160, 2000)); g.momentum(0, -33, stop_after=0.25); g.wait(0.02); g.finger(ramp(-160, 2000)); g.momentum(0, -33); save("second-flick", g)
g = G(); g.finger(ramp(-160, 2000)); g.momentum(0, -33, stop_after=0.25); g.add(phase=128); g.wait(0.3); g.add(phase=8); save("touch-stops-glide", g)
g = G(); g.finger([(0, -1)] * 5 + [(0, 0)] + [(0, -1)] * 3, hold=0.2); save("tiny", g, start=200)
g = G(); g.finger([(-6, -3)] * 40, hold=0.2); save("diagonal", g, start=200)
g = G(); g.finger(ramp(-400, 800, "x"), hold=0.2); save("horizontal", g, layout="horizontal")
g = G(); g.finger(ramp(-200, 600, "x"), hold=0.2); save("nested-inner-x", g, layout="nested", at="inner")
g = G(); g.finger(ramp(-300, 600), hold=0.2); save("nested-inner-y", g, layout="nested", at="inner")
g = G(); g.finger([(-6, -3)] * 40, hold=0.2); save("nested-diagonal", g, layout="nested", at="inner")
# A view that scrolls both ways (akref --both, with or without --free; T134), from the middle of
# its grid ("start": [x, y]): a diagonal drag, a drag that starts vertical and turns horizontal,
# the same two lifted in motion, and a diagonal flick that reaches the left edge while it still
# moves down the grid.


def ramp2(tx, ty, speed):
    """A straight move of (tx, ty) points at `speed` pt/s along it, eased in over 50 ms."""
    n = max(1, round((tx * tx + ty * ty) ** 0.5 / (speed * DT)))
    f = [min(1, (i + 1) / 6) for i in range(n)]
    k = 1 / sum(f)
    return list(zip(whole([tx * k * v for v in f]), whole([ty * k * v for v in f])))


def curve(n1, n2, v):
    """n1 steps straight up the grid at v points a step, then n2 steps turning to the left."""
    import math
    out = [(0.0, -v)] * n1
    for i in range(n2):
        a = math.pi / 2 * (i + 1) / n2
        out.append((-v * math.sin(a), -v * math.cos(a)))
    return list(zip(whole([d[0] for d in out]), whole([d[1] for d in out])))


g = G(); g.finger([(-6, -3)] * 40, hold=0.2); save("xy-diagonal", g, start=[1500, 1500], layout="both")
g = G(); g.finger(curve(25, 25, 5), hold=0.2); save("xy-curve", g, start=[1500, 1500], layout="both")
g = G(); g.finger(ramp2(-200, -100, 2000)); g.momentum(-30, -15); save("xy-diagonal-flick", g, start=[1500, 1500], layout="both")
g = G(); g.finger(curve(12, 12, 14)); g.momentum(-28, 0); save("xy-curve-flick", g, start=[1500, 1500], layout="both")
g = G(); g.finger(ramp2(160, -160, 2000)); g.momentum(24, -24); save("xy-edge-flick", g, start=[150, 1500], layout="both")
g = G()
for _ in range(1):
    g.add(0, -1, line=True)
save("wheel-1", g, start=200)
g = G()
for _ in range(5):
    g.add(0, -1, line=True, dt=0.06)
save("wheel-5", g, start=200)
print("written", len(os.listdir(out)))
