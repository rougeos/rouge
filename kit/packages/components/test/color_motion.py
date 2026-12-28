#!/usr/bin/env python3
"""A color and a size on the same spring are as far on their way as each other (T2346), read from
test/app/colorMotion.tsx while its spring runs: the box's width says how far the spring is; the fills
and the letters' ink say how far each color is, as the screen mixes it.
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


def rgba(fill):
    return [int((fill or "#00000000")[i:i + 2], 16) for i in (1, 3, 5, 7)]


def read(a):
    """The spring's width, the fills, and each ink's pixel furthest from the ground."""
    ids = ("cm-size",) + FILLS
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
            for t, (width, fill, ink) in samples:
                p = [(w - start[0][0]) / (end[0][0] - start[0][0]) for w in width]
                told = {"t": t, "size": [round(x, 3) for x in p]}
                for id in FILLS:
                    told[id] = [fill[id][i] for i in (0, 1)]
                for id in INKS:
                    s, e = start[2][id], end[2][id]
                    k = max(range(3), key=lambda i: abs(e[i] - s[i]))
                    told[id] = [round((ink[id][k] - s[k]) / (e[k] - s[k]), 3) if e[k] != s[k] else None, ink[id]]
                print("SAMPLE", look, told, flush=True)
            print("ENDS", look, {"start": (start[1], start[2]), "end": (end[1], end[2])}, flush=True)
            a.action("cm-go")
            a.inspect.idle(20)
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
