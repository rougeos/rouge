#!/usr/bin/env python3
"""Cut 1 to look at (T1803, not to land): one still scene, without and with what is behind a blur
drawn at half size at once, as the compositor's own picture; and how far apart the two are.

    pictures.py OUT"""

import os
import sys
import time

import run
from run import hc, asked

# Busy pictures (bands of hue, checks and lines), so that there is something to blur.
BUSY = ("012e5a88", "0188502e", "013a7a3a")


def main():
    out = sys.argv[1]
    for scale, size in ((2, (2560, 1600)), (1, (1280, 800))):
        d = run.Desktop((f"pictures-{scale}", 0, 3, 1, size), "shm", scale=scale, colors=BUSY)
        try:
            d.blurred(4)
            shots = {}
            for half in (False, True):
                # Counted from before the switch: it draws a frame at once, which may be the only one.
                before = asked(d.ctl, cmd="material")["stats"]["halved"]
                asked(d.ctl, cmd="set_material", on=True, half=half, reblur=True)
                time.sleep(2)
                png = hc.ask(d.ctl, {"cmd": "picture"}, timeout=60)["png"]
                time.sleep(1)
                drawn = asked(d.ctl, cmd="material")["stats"]["halved"] - before
                if (drawn > 0) != half:
                    raise RuntimeError(f"the switch is not as meant: {drawn} blurs drawn at half size with it {half}")
                with open(os.path.join(out, f"scale{scale}-{'half' if half else 'full'}.png"), "wb") as f:
                    f.write(png)
                shots[half] = hc.png_rgba(png)[2]
        finally:
            d.close()
        apart = [abs(a - b) for x, y in zip(shots[False], shots[True]) for i, (a, b) in enumerate(zip(x, y)) if i % 4 != 3]
        differing = sum(1 for v in apart if v)
        print(f"PICTURES scale {scale}: channels that differ {100 * differing / len(apart):.2f}%, the largest by {max(apart)}, "
              f"the mean of those {sum(apart) / max(differing, 1):.2f}, over 2 of 255: {sum(1 for v in apart if v > 2)}")


if __name__ == "__main__":
    main()
