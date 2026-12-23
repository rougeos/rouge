#!/usr/bin/env python3
"""A single character new in Emoji 18.0 draws from an emoji font that has it (T652). The renderer
gives a character to the emoji font by its Unicode data (`Emoji_Presentation`): with data older than
the character it draws a missing glyph, though the font has it. Our patch adds the nine to the data
(kit/patches/rune, emoji-18-presentation).

No font here is sure to have them, and none is needed: the check makes one as it runs, a few letter
shapes of our code font in one plain color, under the name the renderer looks for ("Noto Color
Emoji"), and the app sees no other system font. Each new character has the glyph of an older emoji
(app/newEmoji.json), and the two are drawn side by side.

- `new-emoji.font`: the older nine are drawn from that font: in its color, each a different picture.
- `new-emoji.<code>`: the new character is the same picture as the older one with its glyph.
Linux, in the headless session (tests/lib/session.sh).
  python3 new_emoji.py"""
import json, os, struct, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App  # noqa: E402
from behaviour import check, failures  # noqa: E402
import caret as C  # noqa: E402

SHOTS = os.path.join(KIT, "tests", "results", "new-emoji")
PAIRS = json.load(open(os.path.join(HERE, "app", "newEmoji.json")))
FAMILY = "Noto Color Emoji"
INK = (230, 0, 120)


def emoji_font(path):
    """Writes a font named FAMILY: for each pair, one simple outline of our code font, in INK."""
    src = open(os.path.join(KIT, "fonts", "files", "FiraCode-VF.ttf"), "rb").read()
    at = {src[i:i + 4]: struct.unpack(">2I", src[i + 8:i + 16]) for i in range(12, 12 + 16 * struct.unpack(">H", src[4:6])[0], 16)}
    t = {k: src[at[k][0]:at[k][0] + at[k][1]] for k in (b"head", b"hhea", b"maxp", b"OS/2", b"hmtx", b"loca", b"glyf", b"post")}
    t[b"head"] = t[b"head"][:8] + bytes(4) + t[b"head"][12:]  # the whole file's sum, not kept
    n = struct.unpack(">H", t[b"maxp"][4:6])[0]
    is_long = struct.unpack(">h", t[b"head"][50:52])[0]
    loca = struct.unpack(f">{n + 1}I", t[b"loca"][:4 * n + 4]) if is_long else [2 * v for v in struct.unpack(f">{n + 1}H", t[b"loca"][:2 * n + 2])]
    # Outlines of their own (not made of other glyphs), in glyph order.
    glyphs = [g for g in range(1, n) if loca[g + 1] > loca[g] and struct.unpack(">h", t[b"glyf"][loca[g]:loca[g] + 2])[0] > 0][:len(PAIRS)]

    chars = sorted((int(p[k], 16), g) for p, g in zip(PAIRS, glyphs) for k in ("new", "old"))
    t[b"cmap"] = struct.pack(">HHHHI", 0, 1, 3, 10, 12) + struct.pack(">HHIII", 12, 0, 16 + 12 * len(chars), 0, len(chars)) \
        + b"".join(struct.pack(">III", c, c, g) for c, g in chars)
    names = [(1, FAMILY), (2, "Regular"), (4, FAMILY), (6, FAMILY.replace(" ", ""))]
    text = b"".join(s.encode("utf-16-be") for _, s in names)
    records, end = b"", 0
    for i, s in names:
        records += struct.pack(">6H", 3, 1, 0x409, i, 2 * len(s), end)
        end += 2 * len(s)
    t[b"name"] = struct.pack(">3H", 0, len(names), 6 + len(records)) + records + text
    # Each glyph is one layer, itself, in the palette's one color.
    k = len(glyphs)
    t[b"COLR"] = struct.pack(">HHIIH", 0, k, 14, 14 + 6 * k, k) + b"".join(struct.pack(">3H", g, i, 1) for i, g in enumerate(glyphs)) \
        + b"".join(struct.pack(">2H", g, 0) for g in glyphs)
    t[b"CPAL"] = struct.pack(">4HIH", 0, 1, 1, 1, 14, 0) + bytes((INK[2], INK[1], INK[0], 255))

    directory, body, start = b"", b"", 12 + 16 * len(t)
    for tag in sorted(t):
        data = t[tag] + b"\0" * (-len(t[tag]) % 4)
        total = sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF
        directory += tag + struct.pack(">3I", total, start + len(body), len(t[tag]))
        body += data
    open(path, "wb").write(struct.pack(">I4H", 0x10000, len(t), 128, 3, 16 * len(t) - 128) + directory + body)


def main():
    os.makedirs(SHOTS, exist_ok=True)
    fonts = tempfile.mkdtemp(prefix="new-emoji-")
    emoji_font(os.path.join(fonts, "emoji.ttf"))
    conf = os.path.join(fonts, "fonts.conf")
    open(conf, "w").write(f"<?xml version='1.0'?><fontconfig><dir>{fonts}</dir><cachedir>{fonts}/cache</cachedir></fontconfig>")
    a = App(bundle=os.path.join(HERE, "app", "dist", "newEmoji.mjs"), size="200x480", env={"FONTCONFIG_FILE": conf})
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
