"""Makes the system's emoji font from the published Noto 3D font (T131): on its branch until the
base system's element takes it. Python's standard library only; the same input gives the same bytes.

    python3 emoji-build.py Noto-3D-128.ttf OUT.ttf

The pictures are not touched. What changes:
- Only the 48 and 96 px pictures are kept, of the four sizes published.
- Emoji are drawn at 41/49 (84%) of their published size: each size of picture declares a larger
  em, and the font's em grows with it. A face is then as large as the Mac's from 24 pt up. In
  smaller text the Mac enlarges its emoji, to 1.25 em up to 16 pt: there a face is about 80% of
  the Mac's (the published size: about 95%). The owner has not chosen the size yet.
- An emoji's advance is exactly one em (it was 1.245).
- The pictures sit 0.11 em higher, as far above and below the baseline as the Mac's.
- Ascent, descent and the other measures of a line keep their share of the text's size, so that a
  line with an emoji in it is as tall as before.

The input is checked for the numbers this counts on: a new release that changes them stops here.
"""
import struct
import sys

# The em of each size of picture kept, in pixels: as published, as made, and how far its pictures
# go up. 41 is the 48 px size, 82 the 96 px one.
STRIKES = {41: (49, 5), 82: (98, 11)}
OLD_EM, OLD_ADVANCE, OLD_HEIGHT = 2048, 2550, 2500
EM = round(OLD_EM * 49 / 41)


def scaled(table: bytearray, *offsets: int) -> None:
    """The signed 16-bit measures at these offsets, as the same share of the new em."""
    for at in offsets:
        (value,) = struct.unpack_from(">h", table, at)
        struct.pack_into(">h", table, at, round(value * EM / OLD_EM))


def one_em(header: bytearray, metrics: bytearray, old: int) -> None:
    """Every advance of `old` in hmtx or vmtx becomes one em; blank glyphs keep their zero."""
    (count,) = struct.unpack_from(">H", header, 34)
    for i in range(count):
        (advance,) = struct.unpack_from(">H", metrics, 4 * i)
        assert advance in (0, old), f"an advance of {advance}"
        if advance:
            struct.pack_into(">H", metrics, 4 * i, EM)
    struct.pack_into(">H", header, 10, EM)


def strike(data: bytes, glyphs: int, em: int, up: int) -> bytes:
    """One size of picture under its new em, each picture `up` pixels higher."""
    out = bytearray(data)
    struct.pack_into(">H", out, 0, em)
    offsets = struct.unpack_from(f">{glyphs + 1}I", data, 4)
    for start, end in zip(offsets, offsets[1:]):
        if end > start:
            (y,) = struct.unpack_from(">h", out, start + 2)
            struct.pack_into(">h", out, start + 2, y + up)
    return bytes(out) + b"\0" * (-len(out) % 4)


def sbix(data: bytes, glyphs: int) -> bytes:
    version, flags, count = struct.unpack_from(">HHI", data)
    offsets = struct.unpack_from(f">{count}I", data, 8) + (len(data),)
    # A size's own offsets count from its start, so it can be moved whole.
    sizes = {struct.unpack_from(">H", data, a)[0]: data[a:b] for a, b in zip(offsets, offsets[1:])}
    kept = [strike(sizes[old], glyphs, em, up) for old, (em, up) in sorted(STRIKES.items())]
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
    edited = {t: bytearray(tables[t]) for t in (b"head", b"hhea", b"hmtx", b"vhea", b"vmtx", b"OS/2", b"post")}

    (em,) = struct.unpack_from(">H", edited[b"head"], 18)
    assert em == OLD_EM, f"an em of {em}"
    struct.pack_into(">H", edited[b"head"], 18, EM)
    one_em(edited[b"hhea"], edited[b"hmtx"], OLD_ADVANCE)
    one_em(edited[b"vhea"], edited[b"vmtx"], OLD_HEIGHT)
    scaled(edited[b"hhea"], 4, 6, 8)  # Ascent, descent, line gap.
    struct.pack_into(">hh", edited[b"vhea"], 4, EM // 2, -(EM // 2))  # A column one em wide.
    struct.pack_into(">h", edited[b"OS/2"], 2, EM)  # The average advance.
    # Sub- and superscript and strikeout; the typographic and Windows line; x and capital height.
    scaled(edited[b"OS/2"], *range(10, 30, 2), 68, 70, 72, 74, 76, 86, 88)
    scaled(edited[b"post"], 8, 10)  # The underline's place and thickness.

    tables.update({t: bytes(d) for t, d in edited.items()})
    tables[b"sbix"] = sbix(tables[b"sbix"], glyphs)
    print(f"{out}: {write(out, flavor, tables)} bytes")


if __name__ == "__main__":
    main()
