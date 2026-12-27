"""Makes the system's emoji font from the published Noto 3D font (T131; os/docs/fonts.md).
Python's standard library only; the same input gives the same bytes.

    python3 emoji-font.py Noto-3D-128.ttf OUT.ttf

The pictures themselves are not touched. What changes:
- Only the 48 and 96 px pictures are kept, of the four sizes published.
- Emoji are drawn at 41/49 (84%) of their published size, as large as the Mac's from 24 pt up:
  each size of picture declares a larger em. In smaller text the framework's renderer enlarges
  them, as the Mac does.
- An emoji's advance is exactly one em (it was 1.245).
- The pictures sit 0.11 em higher, as far above and below the baseline as the Mac's.
- A picture's place is written from the baseline. As published it counts from the lower edge of an
  outline that is never drawn, half an em lower: FreeType adds that edge and HarfBuzz does not, so
  GTK 4 cut off the lower part of every emoji. The outline now stands on the baseline.
- The line has two sets of numbers, for two kinds of program. The typographic one, with the flag that
  asks for it, is that of the interface font, Inter, in the same em: our renderer, GTK and Chromium
  read it, and an emoji does not make a line of the interface taller. The older one (`hhea`) is the
  pictures' own, one em with every picture inside: Qt draws a font of pictures so that this line
  fills the text's size, and with Inter's its emoji came out a fifth too small.
- An empty `bdat` table, Apple's old one for pictures, is added for Qt alone (seen in 6.11.3). For a font
  of pictures Qt works out the line from the size of a picture, as if it were the em, and a line of
  12 px became 124; it leaves that out where it finds this table. FreeType reads it only beside a
  `bloc` table, which there is none of.

The input is checked for the numbers this counts on: a new release that changes them stops here.
"""
import struct
import sys

EM = 2048  # As published.
LINE = (1984, -494, 0)  # Ascent, descent and line gap: Inter's (kit/fonts/files/InterVariable.ttf).
FILLED = (1829, -219, 0)  # One em. The pictures reach from 0.888 em to -0.102 em.
USE_TYPOGRAPHIC_LINE = 1 << 7
# Each size of picture kept, by its published em in pixels: the em as made, the pictures' published
# place and their place as made (their lower edge, in pixels). 41 is the 48 px size, 82 the 96 px one.
STRIKES = {41: (49, 10, -5), 82: (98, 20, -9)}
OLD_ADVANCE, OLD_HEIGHT = 2550, 2500
OLD_LINE = (1900, -500, 0)
# Every emoji has one and the same outline, a rectangle: right, bottom, top (the left is 0).
OLD_BOX, BOX = (2550, -1000, 2500), (EM, 0, FILLED[0])


def outline(right: int, bottom: int, top: int) -> bytes:
    """The rectangle as a glyph: its box, one contour of four points, each a step from the last."""
    header = struct.pack(">hhhhh", 1, 0, bottom, right, top)
    return header + struct.pack(">HH4B4h", 3, 0, 0x11, 0x21, 0x11, 0x21, right, -right, bottom, top - bottom)


def one_em(header: bytearray, metrics: bytearray, old: int, extent: int) -> None:
    """Every advance of `old` in hmtx or vmtx becomes one em; blank glyphs keep their zero."""
    (count,) = struct.unpack_from(">H", header, 34)
    for i in range(count):
        advance, bearing = struct.unpack_from(">Hh", metrics, 4 * i)
        assert advance in (0, old) and bearing == 0, f"an advance of {advance}, a bearing of {bearing}"
        if advance:
            struct.pack_into(">H", metrics, 4 * i, EM)
    # The largest advance; the least bearing before (0) and after an outline; the largest extent.
    struct.pack_into(">Hhhh", header, 10, EM, 0, EM - extent, extent)


def strike(data: bytes, glyphs: int, em: int, old: int, new: int) -> bytes:
    """One size of picture under its new em, each picture in its new place."""
    out = bytearray(data)
    struct.pack_into(">H", out, 0, em)
    offsets = struct.unpack_from(f">{glyphs + 1}I", data, 4)
    for start, end in zip(offsets, offsets[1:]):
        if end > start:
            place = struct.unpack_from(">hh", out, start)
            assert place == (0, old), f"a picture at {place}"
            struct.pack_into(">h", out, start + 2, new)
    return bytes(out) + b"\0" * (-len(out) % 4)


def sbix(data: bytes, glyphs: int) -> bytes:
    version, flags, count = struct.unpack_from(">HHI", data)
    offsets = struct.unpack_from(f">{count}I", data, 8) + (len(data),)
    # A size's own offsets count from its start, so it can be moved whole.
    sizes = {struct.unpack_from(">H", data, a)[0]: data[a:b] for a, b in zip(offsets, offsets[1:])}
    kept = [strike(sizes[old], glyphs, *how) for old, how in sorted(STRIKES.items())]
    head, at = struct.pack(">HHI", version, flags, len(kept)), 8 + 4 * len(kept)
    for size in kept:
        head += struct.pack(">I", at)
        at += len(size)
    return head + b"".join(kept)


def checksum(data: bytes) -> int:
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF


def write(path: str, flavor: int, tables: dict[bytes, bytes]) -> int:
    tables[b"head"] = tables[b"head"][:8] + bytes(4) + tables[b"head"][12:]
    count = len(tables)
    power = count.bit_length() - 1
    header = struct.pack(">IHHHH", flavor, count, 16 << power, power, 16 * count - (16 << power))
    records, body, at, starts = b"", b"", 12 + 16 * count, {}
    for tag in sorted(tables):
        data, starts[tag] = tables[tag], at
        records += struct.pack(">4sIII", tag, checksum(data), at, len(data))
        body += data + b"\0" * (-len(data) % 4)
        at += len(data) + -len(data) % 4
    whole = bytearray(header + records + body)
    struct.pack_into(">I", whole, starts[b"head"] + 8, (0xB1B0AFBA - checksum(bytes(whole))) & 0xFFFFFFFF)
    with open(path, "wb") as f:
        f.write(whole)
    return len(whole)


def main() -> None:
    source, out = sys.argv[1:]
    with open(source, "rb") as f:
        font = f.read()
    flavor, count = struct.unpack_from(">IH", font)
    tables = {}
    for i in range(count):
        tag, _, offset, length = struct.unpack_from(">4sIII", font, 12 + 16 * i)
        tables[tag] = font[offset : offset + length]
    (glyphs,) = struct.unpack_from(">H", tables[b"maxp"], 4)
    head, hhea, hmtx, vhea, vmtx, os2 = (
        bytearray(tables[t]) for t in (b"head", b"hhea", b"hmtx", b"vhea", b"vmtx", b"OS/2")
    )
    right, bottom, top = BOX

    (em,) = struct.unpack_from(">H", head, 18)
    assert em == EM, f"an em of {em}"
    assert struct.unpack_from(">4h", head, 36) == (0, OLD_BOX[1], OLD_BOX[0], OLD_BOX[2]), "the font's box"
    struct.pack_into(">4h", head, 36, 0, FILLED[1], EM, FILLED[0])
    old = outline(*OLD_BOX)
    assert tables[b"glyf"] == old * (len(tables[b"glyf"]) // len(old)), "an outline that is no rectangle"
    tables[b"glyf"] = tables[b"glyf"].replace(old, outline(*BOX))

    one_em(hhea, hmtx, OLD_ADVANCE, right)
    one_em(vhea, vmtx, OLD_HEIGHT, top - bottom)
    assert struct.unpack_from(">3h", hhea, 4) == struct.unpack_from(">3h", os2, 68) == OLD_LINE, "the line"
    struct.pack_into(">3h", hhea, 4, *FILLED)
    struct.pack_into(">3hHH", os2, 68, *LINE, LINE[0], -LINE[1])  # The typographic line, and Windows'.
    version, flags = struct.unpack_from(">H", os2)[0], struct.unpack_from(">H", os2, 62)[0]
    assert version >= 4, "a table without the flag"
    struct.pack_into(">H", os2, 62, flags | USE_TYPOGRAPHIC_LINE)
    struct.pack_into(">hh", vhea, 4, EM // 2, -(EM // 2))  # A column one em wide.
    struct.pack_into(">h", os2, 2, EM)  # The average advance.

    for tag, data in ((b"head", head), (b"hhea", hhea), (b"hmtx", hmtx), (b"vhea", vhea), (b"vmtx", vmtx), (b"OS/2", os2)):
        tables[tag] = bytes(data)
    tables[b"sbix"] = sbix(tables[b"sbix"], glyphs)
    tables[b"bdat"] = struct.pack(">I", 0x00020000)  # Its version and nothing after it.
    print(f"{out}: {write(out, flavor, tables)} bytes")


if __name__ == "__main__":
    main()
