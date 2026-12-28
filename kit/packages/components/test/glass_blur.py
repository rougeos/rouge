#!/usr/bin/env python3
"""Where the glass of a card that fades with a blur ends (T1598): the card held part way, on both painters.

Each figure is the largest step between two neighboring pixels within 5 pt of a card's side, of 255, in
what the glass alone adds: the card's row less the ground's own row (`ground`) and less the same card
without glass (`plain`). A shape blurred by 8 pt has steps of a level or two; a sharp one has one large step.
  python3 glass_blur.py"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, screenshot  # noqa: E402
import png  # noqa: E402

SHOTS = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "glass-blur")
X, W, H, NEAR = 160, 240, 56, 5
ROWS = {"rest": 60, "plain": 200, "glass": 340, "once": 480, "twice": 620}


def line(rows, y):
    """The mean of the 9 lines round a card's middle, per pixel and channel."""
    middle = rows[y + H // 2 - 4:y + H // 2 + 5]
    return [[sum(r[x][c] for r in middle) / 9 for c in range(3)] for x in range(640)]


def column(rows, y):
    """The same down a card's middle, from 40 pt above it to 40 under it (x 270 to 278)."""
    return [[sum(rows[v][x][c] for x in range(270, 279)) / 9 for c in range(3)] for v in range(y - 40, y + H + 40)]


def step(values, at, inward=1):
    # From 5 pt outside to 20 inside.
    lo, hi = (at - NEAR, at + 20) if inward > 0 else (at - 20, at + NEAR)
    return round(max(abs(values[i + 1][c] - values[i][c]) for i in range(lo, hi) for c in range(3)), 1)


def less(a, b):
    return [[p - q for p, q in zip(x, y)] for x, y in zip(a, b)]


def main():
    os.makedirs(SHOTS, exist_ok=True)
    seen = 0
    for painter in ("cpu", "gpu"):
        a = App(painter=painter, n=78, size="640x760", bundle=os.path.join(HERE, "app", "dist", "glassBlur.mjs"))
        try:
            a.wait_first_frame(60)
            a.wait_sockets()
            a.inspect.call("appearance", dark=False)
            for ground in ("flat", "end", "stripes"):
                a.inspect.act(f"gb-{ground}")
                a.inspect.idle(5)
                path = os.path.join(SHOTS, f"{painter}-{ground}.png")
                screenshot(a, path)
                w, h, rows = png.read(path)
                assert (w, h) == (640, 760), (w, h)
                plain, plain_down = line(rows, ROWS["plain"]), column(rows, ROWS["plain"])
                bare = line(rows, 130 - H // 2)
                for name in ("rest", "plain", "glass", "once", "twice"):
                    across, down = line(rows, ROWS[name]), column(rows, ROWS[name])
                    if name == "plain":
                        across = less(across, bare)
                    else:
                        across, down = less(across, plain), less(down, plain_down)
                    print(f"SEEN {painter} {ground} {name}: start {step(across, X)}, end {step(across, X + W, -1)}, top {step(down, 40)}, bottom {step(down, 40 + H, -1)}", flush=True)
                    if name in ("glass", "once", "twice"):
                        for side, at in (("start", X), ("end", X + W)):
                            print(f"  {side}, 20 pt before to 20 after:", " ".join(f"{max(across[i], key=abs):.0f}" for i in range(at - 20, at + 20)))
                    seen += 1
            print(f"SEEN {painter} drawn on:", (a.inspect.call("window").get("drawnOn") or {}).get("on"))
        finally:
            a.stop()
    print(f"PASS glass-blur: {seen} rows measured, 0 failed" if seen == 30 else f"FAIL glass-blur: {seen} rows of 30")
    sys.exit(seen != 30)


if __name__ == "__main__":
    main()
