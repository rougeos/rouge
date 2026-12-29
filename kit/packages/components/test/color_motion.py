#!/usr/bin/env python3
"""A color and a size on the same spring are as far on their way as each other (T2346), read from
test/app/colorMotion.tsx while its spring runs: the box's width says how far the spring is, and each fill and each
letter's ink how far its color is: of black to white in lightness (colors are mixed in Oklab), of a
change of alpha in the pixel itself. Each is where the box is, between the box's place read before
the color and after it, give or take SLACK.
  python3 color_motion.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "color-motion")
FILLS = ("cm-fill", "cm-fill-ink")
INKS = ("cm-ink", "cm-ink-token")
SLACK = 0.06


def lightness(v):
    """Oklab's lightness of a gray of 0 to 255."""
    v /= 255
    return (v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4) ** (1 / 3)


def rgba(fill):
    return [int((fill or "#00000000")[i:i + 2], 16) for i in (1, 3, 5, 7)]


def read(a):
    """The spring's width, the fills, and each ink's pixel furthest from the ground."""
    ids = ("cm-size",) + FILLS  # one dump: the same frame
    before = a.inspect.call("drawn", ids=list(ids))
    ink = {}
    for id in INKS:
        p = os.path.join(SHOTS, f"{id}.png")
        a.inspect.call("snapshot", path=p, id=id)
        w, h, rows = C.read_png(p)[:3]
        # The middle of the second letter, a solid block.
        ink[id] = list(rows[h // 2][w * 3 // 8][:3])
    after = a.inspect.call("drawn", ids=list(ids))
    width = [d["cm-size"]["bounds"][2] for d in (before, after)]
    fill = {id: [rgba(d[id].get("fill")) for d in (before, after)] for id in FILLS}
    return width, fill, ink


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "colorMotion.mjs"), size="400x400")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        for dark in (False, True):
            look = "dark" if dark else "light"
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            time.sleep(0.4)
            start = read(a)
            a.action("cm-go")
            t0 = time.time()
            samples = []
            while time.time() - t0 < 4:
                samples.append((round(time.time() - t0, 2), read(a)))
                time.sleep(0.25)
            a.inspect.idle(20)
            time.sleep(0.5)
            end = read(a)
            seen = {id: [] for id in FILLS + INKS}
            for t, (width, fill, ink) in samples:
                low, high = sorted((w - start[0][0]) / (end[0][0] - start[0][0]) for w in width)
                if not 0.08 < low < 0.92:
                    continue
                for id, at in (("cm-fill", lightness(fill["cm-fill"][1][0])),
                               ("cm-fill-ink", (fill["cm-fill-ink"][1][3] - 128) / (224 - 128)),
                               ("cm-ink", lightness(ink["cm-ink"][0])),
                               ("cm-ink-token", (ink["cm-ink-token"][0] - start[2]["cm-ink-token"][0]) / (end[2]["cm-ink-token"][0] - start[2]["cm-ink-token"][0]))):
                    seen[id].append((t, round(low, 3), round(at, 3), round(high, 3)))
            for id, read_at in seen.items():
                off = [r for r in read_at if not r[1] - SLACK <= r[2] <= r[3] + SLACK]
                check(f"color-motion.{look}.{id[3:]}", len(read_at) >= 3 and not off, {"(t, box, color, box)": off[:4] or read_at[:4], "read": len(read_at)})
            a.action("cm-go")
            a.inspect.idle(20)
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
