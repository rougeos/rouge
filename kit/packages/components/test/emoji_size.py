#!/usr/bin/env python3
"""An emoji is larger than its text where the text is small, as the Mac draws it (T131): 1.25 em up to
16 points, half a point more for each point of text above that, and one em from 24 points. The
renderer has the rule (kit/patches/rune, emoji-by-text-size); the framework turns it on.

The font is made as the check runs (made_emoji_font.py): each emoji is one rectangle in a cold color,
SIDE em high with its middle MIDDLE em above the baseline, so its size is read to a part of a pixel.
Two emoji made of several characters are the same rectangle, each their font's one glyph for them.
The font's ascent and descent are the interface font's, so a line that changes is the rule's doing.

- `emoji-size.N`: in text of N points an emoji's height, its middle and the way to the next one.
- `emoji-size.line-N`: the line is as high as without the emoji, and the letter beside it is where it was.
- `emoji-size.mono-N`: in monospace text an emoji stays one em, in two cells.
- `emoji-size.joined`: an emoji made of several characters is as wide as any other.
- `emoji-size.caret`, `.selection`: in a field, where they are beside a letter.
- `emoji-size.wrap`: a line that ends in an emoji breaks when its width is too small for the larger
  emoji and not before, and the emoji is whole inside it.
Linux, in the headless session (tests/lib/session.sh). Pictures: tests/results/emoji-size/.
  python3 emoji_size.py"""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, find, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402
import caret as C  # noqa: E402
import caret_height  # noqa: E402
import made_emoji_font  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "emoji-size")
SIZES = (12, 13, 14, 16, 20, 24, 28)
INK = (0, 90, 240)
SIDE, MIDDLE, WIDE = 0.7, 0.375, 0.6  # in em: how high it is, its middle, and how far to the next
CELL = 0.6  # in em: a character's width in our code font


def emoji(size):
    """An emoji's size in text of `size` points: what the Mac was measured to draw."""
    return 1.25 * size if size <= 16 else max(size, 20 + (size - 16) / 2)


def font():
    glyphs = made_emoji_font.outlines(6)
    face, woman, joiner, rocket, thumb, tone = glyphs
    chars = {0x1F600: face, 0x1F469: woman, 0x200D: joiner, 0x1F680: rocket, 0x1F44D: thumb, 0x1F3FD: tone}
    low, high = MIDDLE - SIDE / 2, MIDDLE + SIDE / 2
    rectangle = [(0.05, low), (0.05, high), (0.55, high), (0.55, low)]
    joined = {(woman, joiner, rocket): face, (thumb, tone): face}
    return chars, {g: [(g, 0)] for g in glyphs}, [(*INK, 255)], {face: rectangle}, joined, (caret_height.ASCENT, caret_height.DESCENT)


def cold(rows):
    """How much of each pixel is an emoji's (0 to 1): letters and the page have no color."""
    return [[max(0.0, min(1.0, (px[2] - px[0]) / (INK[2] - INK[0]))) for px in row] for row in rows]


def spans(lit):
    """The runs of true values, each its first and its last place."""
    edges = [i for i, on in enumerate(lit) if on != (i > 0 and lit[i - 1])] + ([len(lit)] if lit and lit[-1] else [])
    return list(zip(edges[::2], (e - 1 for e in edges[1::2])))


def emojis(rows):
    """Each emoji in a picture, left to right: its left and right, height and middle, in pixels."""
    ink = cold(rows)
    columns = [sum(row[x] for row in ink) for x in range(len(ink[0]))]
    out = []
    for a, b in spans([c > 0.02 for c in columns]):
        full = max(columns[a:b + 1])
        x = columns.index(full, a)
        left, right = a + 1 - columns[a] / full, b + columns[b] / full
        out.append((left, right, full, sum((y + 0.5) * row[x] for y, row in enumerate(ink)) / full))
    return out


def letters(rows):
    """Where the letters' ink is: the pixels darker than the page, emoji and the page left out."""
    page = caret_height.lum(rows[0][-1])
    return {(x, y): px for y, row in enumerate(rows) for x, px in enumerate(row) if px[2] - px[0] < 12 and page - caret_height.lum(px) > 12}


def main():
    os.makedirs(SHOTS, exist_ok=True)
    a = App(bundle=os.path.join(HERE, "app", "dist", "emojiSize.mjs"), size="720x560", env=made_emoji_font.environment(*font()))
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        a.inspect.snapshot(os.path.join(SHOTS, "page.png"))
        tree = a.tree()

        def seen(id, name=None):
            """The size of `id`, in points, and its picture."""
            p = os.path.join(SHOTS, f"{name or id}.png")
            a.inspect.call("snapshot", path=p, id=id)
            return find(tree, id)["bounds"][2:], C.read_png(p)[2]

        size, rows = seen("es-line-28")
        scale = round(len(rows) / size[1], 2)

        def drawn(name, id, want, wide):
            """The two emoji of the line `id` are `want` points in size, `wide` points from one to the next."""
            _, rows = seen(id)
            two = emojis(rows)
            foot = max(y for _, y in letters(rows)) + 1
            got = [{"height": h / scale, "middle": (foot - m) / scale} for _, _, h, m in two]
            step = (two[-1][0] - two[0][0]) / scale if len(two) == 2 else None
            text = int(id.rsplit("-", 1)[1])
            # Each is put on a whole pixel, and a soft edge is a little paler than what it covers.
            ok = step is not None and abs(step - wide) <= 1 / scale \
                and all(abs(g["height"] - SIDE * want) <= 0.2 + 0.2 / scale and abs(g["middle"] - MIDDLE * text) <= 0.3 + 0.5 / scale for g in got)
            check(name, ok, {"em": want, "height": [round(g["height"], 2) for g in got], "wanted": round(SIDE * want, 2),
                             "middle": [round(g["middle"], 2) for g in got], "wanted ": round(MIDDLE * text, 2),
                             "to the next": step and round(step, 2), "wanted  ": round(wide, 2)})

        for n in SIZES:
            (_, high), rows = seen(f"es-line-{n}")
            (_, plain_high), plain = seen(f"es-plain-{n}")
            drawn(f"emoji-size.{n}", f"es-line-{n}", emoji(n), WIDE * emoji(n))
            here, there = letters(rows), letters(plain)
            check(f"emoji-size.line-{n}", high == plain_high and len(rows) == len(plain) and bool(there) and here == there,
                  {"height": high, "without": plain_high, "pixels of the letter": len(there), "differing": len(set(here.items()) ^ set(there.items()))})
            drawn(f"emoji-size.mono-{n}", f"es-mono-{n}", n, 2 * CELL * n)

        joined, line = seen("es-joined"), seen("es-line-14")
        check("emoji-size.joined", joined == line, {"size": joined[0], "wanted": line[0], "emoji": len(emojis(joined[1]))})

        (natural, one), _ = seen("es-fit")
        lines, whole = {}, {}
        for w in range(29, 41):
            (_, high), rows = seen(f"es-wide-{w}")
            lines[w] = round(high / one, 2)
            whole[w] = len(emojis(rows)) == 1 and abs(emojis(rows)[0][2] / scale - SIDE * emoji(14)) <= 0.2 + 0.2 / scale and emojis(rows)[0][1] <= w * scale + 0.1
        right = {w: 1 if w >= natural - 0.05 else 2 for w in lines}
        check("emoji-size.wrap", lines == right and set(right.values()) == {1, 2} and all(whole.values()),
              {"asks for": natural, "lines by width": lines, "cut": [w for w in whole if not whole[w]]})

        carets, highlights = {}, {}
        for id in ("es-field", "es-letters"):
            x, y = centre(a, id)
            pointer("move", int(x), int(y))
            pointer("click")
            key("End")
            time.sleep(0.25)
            got = caret_height.measure(seen(id, f"{id}.caret")[1], scale)
            carets[id] = got and got["caret px"]
            key("ctrl+a")
            time.sleep(0.25)
            # The highlight begins before the first letter: its first column is the highlight alone.
            rows = seen(id, f"{id}.selected")[1]
            page = caret_height.lum(rows[0][0])
            lit = [[abs(caret_height.lum(px) - page) > 12 for px in row] for row in rows]
            first = min((row.index(True) for row in lit if True in row), default=0)
            highlights[id] = spans([row[first] for row in lit])
        for name, it in (("caret", carets), ("selection", highlights)):
            check(f"emoji-size.{name}", bool(it["es-field"]) and it["es-field"] == it["es-letters"],
                  {"with an emoji": it["es-field"], "with letters": it["es-letters"]})
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
