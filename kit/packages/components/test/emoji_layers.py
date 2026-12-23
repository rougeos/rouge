#!/usr/bin/env python3
"""An emoji font of colored layers (COLR) keeps its colors where a pixel is partly covered (T945). The
renderer painted the layers into premultiplied pixels and kept them as straight ones, so a soft edge
or a translucent layer was multiplied by its opacity twice: a dark rim around every shape.

The font is made as the check runs (made_emoji_font.py): a translucent diamond with an opaque one on
it, every edge slanted, so soft. The same emoji is drawn on white and on black, and the two pictures
give each pixel's coverage. The two colors have the same red, and the same green and blue together,
so those are known under any mix of the two: no position of an edge is asked.

- `emoji-layers.drawn`: both layers are there, the translucent one is, and there are soft edges.
- `emoji-layers.color`: every pixel has the color its coverage gives it.
Linux, in the headless session (tests/lib/session.sh).
  python3 emoji_layers.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from behaviour import check, failures  # noqa: E402
import caret as C  # noqa: E402
import made_emoji_font  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "emoji-layers")
UNDER, OVER = (240, 200, 40, 128), (240, 40, 200, 255)
RED, GREEN_AND_BLUE = 240, 240
# In 8 bits, the coverage and the color are each rounded, and the sum of two channels twice.
NEAR = 4


def font():
    """U+1F600: a diamond in UNDER, and a smaller one on it in OVER."""
    emoji, under, over = made_emoji_font.outlines(3)
    diamond = lambda half: [(0.3, 0.35 + half), (0.3 + half * 0.8, 0.35), (0.3, 0.35 - half), (0.3 - half * 0.8, 0.35)]
    return {0x1F600: emoji}, {emoji: [(under, 0), (over, 1)]}, [UNDER, OVER], {emoji: diamond(0.35), under: diamond(0.35), over: diamond(0.18)}


def judge(white, black):
    """How many pixels of each kind there are, and how far the worst color is from what it must be."""
    kinds, worst = {"under": 0, "over": 0, "translucent": 0, "soft": 0}, 0
    for on_white, on_black in zip((px for row in white for px in row), (px for row in black for px in row)):
        cover = 1 - sum(on_white[i] - on_black[i] for i in range(3)) / 765
        if cover <= 0.02:
            continue
        kinds["over" if on_black[2] > on_black[1] else "under"] += 1
        kinds["translucent"] += 0.4 < cover < 0.55
        kinds["soft"] += cover <= 0.4
        worst = max(worst, abs(on_black[0] - cover * RED), abs(on_black[1] + on_black[2] - cover * GREEN_AND_BLUE))
    return kinds, round(worst, 1)


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "emojiLayers.mjs"), size="200x160", env=made_emoji_font.environment(*font()))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)

        def picture(id):
            p = os.path.join(SHOTS, f"{id}.png")
            a.inspect.call("snapshot", path=p, id=id)
            return C.read_png(p)[2]

        kinds, worst = judge(picture("el-white"), picture("el-black"))
    finally:
        a.stop()
    check("emoji-layers.drawn", min(kinds.values()) >= 10, kinds)
    check("emoji-layers.color", worst <= NEAR, {"worst_off": worst, "allowed": NEAR})
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
