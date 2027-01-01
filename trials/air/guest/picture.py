"""Judges a picture of the screen (a PNG of 8-bit colour) by the colours inside one of its windows."""
import struct
import zlib


def rows(path):
    """(width, height, bytes per pixel, the lines of the picture one after another)."""
    data = open(path, "rb").read()
    w, h, depth, colour = struct.unpack(">IIBB", data[16:26])
    if depth != 8 or colour not in (2, 6):
        raise ValueError(f"a PNG of depth {depth} and kind {colour}")
    at, idat = 8, b""
    while at < len(data):
        n = struct.unpack(">I", data[at:at + 4])[0]
        if data[at + 4:at + 8] == b"IDAT":
            idat += data[at + 8:at + 8 + n]
        at += 12 + n
    return w, h, 3 if colour == 2 else 4, zlib.decompress(idat)


def lines(w, h, size, raw):
    wide = w * size
    before = bytes(wide)
    for y in range(h):
        at = y * (wide + 1)
        kind, line = raw[at], bytearray(raw[at + 1:at + 1 + wide])
        if kind:
            for i in range(wide):
                left = line[i - size] if i >= size else 0
                up = before[i]
                if kind == 1:
                    line[i] = (line[i] + left) & 255
                elif kind == 2:
                    line[i] = (line[i] + up) & 255
                elif kind == 3:
                    line[i] = (line[i] + (left + up) // 2) & 255
                else:
                    corner = before[i - size] if i >= size else 0
                    p = left + up - corner
                    a, b, c = abs(p - left), abs(p - up), abs(p - corner)
                    line[i] = (line[i] + (left if a <= b and a <= c else up if b <= c else corner)) & 255
        before = line
        yield line


def count(path, box, colours):
    """For each colour, how many of every second pixel of every second line inside BOX
    (x, y, width, height, as fractions of the picture) are within 12 of it."""
    w, h, size, raw = rows(path)
    x0, y0 = max(0, int(box[0] * w)), max(0, int(box[1] * h))
    x1, y1 = min(w, int((box[0] + box[2]) * w)), min(h, int((box[1] + box[3]) * h))
    got = [0] * len(colours)
    for y, line in enumerate(lines(w, h, size, raw)):
        if y >= y1:
            break
        if y < y0 or y % 2:
            continue
        for x in range(x0 * size, x1 * size, 2 * size):
            for n, colour in enumerate(colours):
                if all(abs(line[x + i] - colour[i]) <= 12 for i in range(3)):
                    got[n] += 1
    return got
