#!/usr/bin/env python3
"""A single character new in Emoji 18.0 draws from an emoji font that has it (T652). The renderer
gives a character to the emoji font by its Unicode data (`Emoji_Presentation`): with data older than
the character it draws a missing glyph, though the font has it. Our patch adds the nine to the data
(kit/patches/rune, emoji-18-presentation).

No font here is sure to have them, and none is needed: the check makes one as it runs
(made_emoji_font.py), a few letter shapes in one plain color. Each new character has the glyph of an
older emoji (app/newEmoji.json), and the two are drawn side by side.

- `new-emoji.font`: the older nine are drawn from that font: in its color, each a different picture.
- `new-emoji.<code>`: the new character is the same picture as the older one with its glyph.
Linux, in the headless session (tests/lib/session.sh).
  python3 new_emoji.py"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from behaviour import check, failures  # noqa: E402
import caret as C  # noqa: E402
import made_emoji_font  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "new-emoji")
PAIRS = json.load(open(os.path.join(HERE, "app", "newEmoji.json")))
INK = (230, 0, 120)


def font():
    """For each pair, one outline of our code font as one layer, itself, in INK."""
    glyphs = made_emoji_font.outlines(len(PAIRS))
    chars = {int(p[k], 16): g for p, g in zip(PAIRS, glyphs) for k in ("new", "old")}
    return chars, {g: [(g, 0)] for g in glyphs}, [(*INK, 255)]


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "newEmoji.mjs"), size="200x480", env=made_emoji_font.environment(*font()))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)

        def picture(id):
            p = os.path.join(SHOTS, f"{id}.png")
            a.inspect.call("snapshot", path=p, id=id)
            return C.read_png(p)[2]

        old = {p["new"]: picture(f"ne-old-{p['new']}") for p in PAIRS}
        new = {p["new"]: picture(f"ne-new-{p['new']}") for p in PAIRS}
        a.inspect.snapshot(os.path.join(SHOTS, "page.png"))
    finally:
        a.stop()
    # An emoji is drawn at its text's opacity, so INK comes out paler: what tells it is its red, far
    # above its green. Text and the box of a missing glyph are gray.
    in_ink = {c: sum(px[0] - px[1] >= 180 for row in rows for px in row) for c, rows in old.items()}
    different = len({json.dumps(rows) for rows in old.values()})
    check("new-emoji.font", min(in_ink.values()) > 0 and different == len(PAIRS), {"pixels_in_its_color": in_ink, "different_pictures": different})
    for p in PAIRS:
        c = p["new"]
        off = sum(x != y for r, s in zip(new[c], old[c]) for x, y in zip(r, s))
        check(f"new-emoji.{c}", off == 0, {"is": p["is"], "pixels_differing": off})
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
