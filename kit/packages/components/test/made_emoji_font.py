"""An emoji font made as a check runs, for the checks that need one with known glyphs and colors:
simple outlines of our code font (or polygons in their place) as colored layers, under the family
name the renderer looks for. Its writer, `environment`, gives the app no other system font."""
import math, os, struct, tempfile

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
FAMILY = "Noto Color Emoji"


def tables():
    """Our code font's tables that the made font keeps, and where each glyph's outline is."""
    src = open(os.path.join(KIT, "fonts", "files", "CommitMono-VF.ttf"), "rb").read()
    at = {src[i:i + 4]: struct.unpack(">2I", src[i + 8:i + 16]) for i in range(12, 12 + 16 * struct.unpack(">H", src[4:6])[0], 16)}
    t = {k: src[at[k][0]:at[k][0] + at[k][1]] for k in (b"head", b"hhea", b"maxp", b"OS/2", b"hmtx", b"loca", b"glyf", b"post")}
    t[b"head"] = t[b"head"][:8] + bytes(4) + t[b"head"][12:]  # the whole file's sum, not kept
    n = struct.unpack(">H", t[b"maxp"][4:6])[0]
    is_long = struct.unpack(">h", t[b"head"][50:52])[0]
    loca = struct.unpack(f">{n + 1}I", t[b"loca"][:4 * n + 4]) if is_long else [2 * v for v in struct.unpack(f">{n + 1}H", t[b"loca"][:2 * n + 2])]
    # A monospace font may give its one width once: a width for each glyph, for `write` to change.
    widths = struct.unpack(">H", t[b"hhea"][34:36])[0]
    last = t[b"hmtx"][4 * widths - 4:4 * widths - 2]
    t[b"hmtx"] = t[b"hmtx"][:4 * widths] + b"".join(last + t[b"hmtx"][4 * widths + 2 * i:4 * widths + 2 * i + 2] for i in range(n - widths))
    t[b"hhea"] = t[b"hhea"][:34] + struct.pack(">H", n)
    return t, loca


def outlines(count):
    """The first glyphs with an outline of their own (not made of other glyphs)."""
    t, loca = tables()
    return [g for g in range(1, len(loca) - 1) if loca[g + 1] > loca[g] and struct.unpack(">h", t[b"glyf"][loca[g]:loca[g] + 2])[0] > 0][:count]


def polygon(points):
    """A glyph of one straight-sided shape, its points clockwise, in font units."""
    xs, ys = [x for x, _ in points], [y for _, y in points]
    steps = lambda v: struct.pack(f">{len(v)}h", *(b - a for a, b in zip([0] + v, v)))
    return struct.pack(">5h", 1, min(xs), min(ys), max(xs), max(ys)) + struct.pack(">2H", len(points) - 1, 0) + b"\1" * len(points) + steps(xs) + steps(ys)


def joined(ligatures):
    """The table (GSUB) that draws a row of glyphs as one: `ligatures`, the glyphs to the one."""
    firsts = sorted({its[0] for its in ligatures})
    sets, at = b"", 6 + 2 * len(firsts)
    places = []
    for first in firsts:
        own = [struct.pack(f">2H{len(its) - 1}H", one, len(its), *its[1:]) for its, one in ligatures.items() if its[0] == first]
        starts = [2 + 2 * len(own) + sum(map(len, own[:i])) for i in range(len(own))]
        places.append(at + len(sets))
        sets += struct.pack(f">{1 + len(own)}H", len(own), *starts) + b"".join(own)
    subtable = struct.pack(f">{3 + len(firsts)}H", 1, at + len(sets), len(firsts), *places) + sets \
        + struct.pack(f">{2 + len(firsts)}H", 1, len(firsts), *firsts)
    scripts = struct.pack(">H4sH", 1, b"DFLT", 8) + struct.pack(">2H", 4, 0) + struct.pack(">4H", 0, 0xFFFF, 1, 0)
    features = struct.pack(">H4sH", 1, b"ccmp", 8) + struct.pack(">3H", 0, 1, 0)
    lookups = struct.pack(">2H", 1, 4) + struct.pack(">4H", 4, 0, 1, 8) + subtable
    ends = [10, 10 + len(scripts), 10 + len(scripts) + len(features)]
    return struct.pack(">I3H", 0x10000, *ends) + scripts + features + lookups


def write(path, chars, layers, colors, polygons={}, ligatures={}, extent=None):
    """`chars`: character code to glyph. `layers`: glyph to its layers, lowest first, each the glyph
    whose outline it fills and its color. `colors`: (r, g, b, a). `polygons`: glyph to the points, in
    ems, that take the place of its outline. `ligatures`: a row of glyphs to the one drawn for it.
    `extent`: the font's ascent and descent, in ems."""
    t, loca = tables()
    upem = struct.unpack(">H", t[b"head"][18:20])[0]
    glyf, hmtx = bytearray(t[b"glyf"]), bytearray(t[b"hmtx"])
    for g, points in polygons.items():
        shape = polygon([(round(x * upem), round(y * upem)) for x, y in points])
        assert len(shape) <= loca[g + 1] - loca[g], "a glyph with a longer outline is needed"
        assert g < struct.unpack(">H", t[b"hhea"][34:36])[0], "a glyph with a width of its own is needed"
        glyf[loca[g]:loca[g] + len(shape)] = shape
        hmtx[4 * g + 2:4 * g + 4] = shape[2:4]  # its left side is its shape's
    t[b"glyf"], t[b"hmtx"] = bytes(glyf), bytes(hmtx)

    if extent:
        # Upwards: one that ends on half a pixel in the font it is taken from must round the same way.
        up, down = (math.ceil(v * upem) for v in extent)
        t[b"hhea"] = t[b"hhea"][:4] + struct.pack(">3h", up, -down, 0) + t[b"hhea"][10:]
        t[b"OS/2"] = t[b"OS/2"][:68] + struct.pack(">3h2H", up, -down, 0, up, down) + t[b"OS/2"][78:]
    if ligatures:
        t[b"GSUB"] = joined(ligatures)
    chars = sorted(chars.items())
    t[b"cmap"] = struct.pack(">HHHHI", 0, 1, 3, 10, 12) + struct.pack(">HHIII", 12, 0, 16 + 12 * len(chars), 0, len(chars)) \
        + b"".join(struct.pack(">III", c, c, g) for c, g in chars)
    names = [(1, FAMILY), (2, "Regular"), (4, FAMILY), (6, FAMILY.replace(" ", ""))]
    text = b"".join(s.encode("utf-16-be") for _, s in names)
    records, end = b"", 0
    for i, s in names:
        records += struct.pack(">6H", 3, 1, 0x409, i, 2 * len(s), end)
        end += 2 * len(s)
    t[b"name"] = struct.pack(">3H", 0, len(names), 6 + len(records)) + records + text
    bases, all_layers = b"", []
    for g, its in sorted(layers.items()):
        bases += struct.pack(">3H", g, len(all_layers), len(its))
        all_layers += its
    t[b"COLR"] = struct.pack(">HHIIH", 0, len(layers), 14, 14 + len(bases), len(all_layers)) + bases \
        + b"".join(struct.pack(">2H", g, color) for g, color in all_layers)
    t[b"CPAL"] = struct.pack(">4HIH", 0, len(colors), 1, len(colors), 14, 0) + b"".join(bytes((b, g, r, a)) for r, g, b, a in colors)

    directory, body, start = b"", b"", 12 + 16 * len(t)
    for tag in sorted(t):
        data = t[tag] + b"\0" * (-len(t[tag]) % 4)
        total = sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF
        directory += tag + struct.pack(">3I", total, start + len(body), len(t[tag]))
        body += data
    open(path, "wb").write(struct.pack(">I4H", 0x10000, len(t), 128, 3, 16 * len(t) - 128) + directory + body)


def environment(*font, **more):
    """What an app is started with to see the made font and no other system font (`write`'s arguments)."""
    fonts = tempfile.mkdtemp(prefix="made-emoji-")
    write(os.path.join(fonts, "emoji.ttf"), *font, **more)
    conf = os.path.join(fonts, "fonts.conf")
    open(conf, "w").write(f"<?xml version='1.0'?><fontconfig><dir>{fonts}</dir><cachedir>{fonts}/cache</cachedir></fontconfig>")
    return {"FONTCONFIG_FILE": conf}
