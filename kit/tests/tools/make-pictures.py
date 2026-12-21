#!/usr/bin/env python3
"""Makes the test pictures of the image element (docs/images.md) in tests/data/pictures/: shapes
and gradients at known colors, drawn here, so a check can read a color at a known place. Run once
and commit what it writes (it needs Pillow, which is MIT-CMU licensed and used only here):

    python3 tests/tools/make-pictures.py

The pictures:
- card.{png,jpg,webp,svg}: 400x200, its left half red (#e03030), its right half blue (#3050e0),
  a yellow square (#f0c020) of 80 at its center. The same drawing in four formats.
- tall.png: 100x300, top third green (#30a050), the rest gray (#808080): a picture taller than wide.
- icon-16.png, icon-32.png, icon.svg: a white house on a teal tile (#208080), for 16 points at
  scale 1 and 2.
- corrupt.png: a PNG signature followed by nothing that decodes.
- large.png: 7680x4320 (8K), a gradient from left to right, #3d4a5c through #5b4a6b to #8a6a52
  (the desktop's wallpaper colors), to be drawn much smaller than it is; a few kilobytes.
- wallpaper-5k.png: 5120x2880 (5K), a gradient from left to right, #1f5f6b through #6b8f71 to
  #e0a458: the desktop background's test wallpaper, unlike its fallback gradient
"""
import os
import struct
import zlib

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "data", "pictures")

RED, BLUE, YELLOW = (0xE0, 0x30, 0x30), (0x30, 0x50, 0xE0), (0xF0, 0xC0, 0x20)
GREEN, GRAY, TEAL = (0x30, 0xA0, 0x50), (0x80, 0x80, 0x80), (0x20, 0x80, 0x80)


def card():
    im = Image.new("RGB", (400, 200), RED)
    d = ImageDraw.Draw(im)
    d.rectangle([200, 0, 399, 199], fill=BLUE)
    d.rectangle([160, 60, 239, 139], fill=YELLOW)
    return im


def house(size):
    im = Image.new("RGBA", (size, size), TEAL + (255,))
    d = ImageDraw.Draw(im)
    u = size / 16
    d.polygon([(8 * u, 3 * u), (13 * u, 8 * u), (3 * u, 8 * u)], fill=(255, 255, 255, 255))
    d.rectangle([4 * u, 8 * u, 12 * u - 1, 13 * u - 1], fill=(255, 255, 255, 255))
    d.rectangle([7 * u, 10 * u, 9 * u - 1, 13 * u - 1], fill=TEAL + (255,))
    return im


def write_banded_png(path, w, h, stops=((0x3D, 0x4A, 0x5C), (0x5B, 0x4A, 0x6B), (0x8A, 0x6A, 0x52))):
    """A w by h PNG whose every row is the same gradient through three `stops` (by default
    #3d4a5c, #5b4a6b, #8a6a52): the first row written whole, every other filtered as "the row
    above", so the file stays a few kilobytes however large the picture is."""
    row = bytearray()
    for x in range(w):
        t = x / (w - 1)
        a, b, k = (stops[0], stops[1], t * 2) if t < 0.5 else (stops[1], stops[2], t * 2 - 1)
        row += bytes(round(a[i] + (b[i] - a[i]) * k) for i in range(3))
    zero = bytes(1 + 3 * w)
    zero = b"\x02" + zero[1:]
    raw = zlib.compressobj(9)
    data = raw.compress(b"\x00" + bytes(row)) + b"".join(raw.compress(zero) for _ in range(h - 1)) + raw.flush()

    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body) & 0xFFFFFFFF)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + chunk(b"IDAT", data) + chunk(b"IEND", b""))


def hexa(c):
    return "#%02x%02x%02x" % c


def main():
    os.makedirs(OUT, exist_ok=True)
    c = card()
    c.save(os.path.join(OUT, "card.png"), optimize=True)
    c.save(os.path.join(OUT, "card.jpg"), quality=92)
    c.save(os.path.join(OUT, "card.webp"), lossless=True)
    with open(os.path.join(OUT, "card.svg"), "w") as f:
        f.write(
            '<svg xmlns="http://www.w3.org/2000/svg" width="400" height="200" viewBox="0 0 400 200">'
            f'<rect width="200" height="200" fill="{hexa(RED)}"/>'
            f'<rect x="200" width="200" height="200" fill="{hexa(BLUE)}"/>'
            f'<rect x="160" y="60" width="80" height="80" fill="{hexa(YELLOW)}"/></svg>\n'
        )
    t = Image.new("RGB", (100, 300), GRAY)
    ImageDraw.Draw(t).rectangle([0, 0, 99, 99], fill=GREEN)
    t.save(os.path.join(OUT, "tall.png"), optimize=True)
    house(16).save(os.path.join(OUT, "icon-16.png"), optimize=True)
    house(32).save(os.path.join(OUT, "icon-32.png"), optimize=True)
    with open(os.path.join(OUT, "icon.svg"), "w") as f:
        f.write(
            '<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16">'
            f'<rect width="16" height="16" fill="{hexa(TEAL)}"/>'
            '<path d="M8 3 L13 8 L3 8 Z" fill="#fff"/><rect x="4" y="8" width="8" height="5" fill="#fff"/>'
            f'<rect x="7" y="10" width="2" height="3" fill="{hexa(TEAL)}"/></svg>\n'
        )
    with open(os.path.join(OUT, "corrupt.png"), "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + b"not a picture" * 4)
    write_banded_png(os.path.join(OUT, "large.png"), 7680, 4320)
    write_banded_png(os.path.join(OUT, "wallpaper-5k.png"), 5120, 2880, ((0x1F, 0x5F, 0x6B), (0x6B, 0x8F, 0x71), (0xE0, 0xA4, 0x58)))
    if os.path.exists(os.path.join(OUT, "large.jpg")):
        os.remove(os.path.join(OUT, "large.jpg"))
    for name in sorted(os.listdir(OUT)):
        print("%-14s %8d bytes" % (name, os.path.getsize(os.path.join(OUT, name))))


if __name__ == "__main__":
    main()
