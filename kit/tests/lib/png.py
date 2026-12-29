"""A picture's pixels, of the PNG files that the compositor, grim and the inspect interface's `snapshot`
write: 8 bits a channel, not interlaced. Read by Pillow where Python has it (the checks' container), and
otherwise here, which takes a second or more for a whole screen (the macOS runner)."""
import io, struct, zlib

try:
    from PIL import Image
except ImportError:
    Image = None


def packed(data, count=None):
    """(width, channels, rows of bytes) of a PNG's bytes: all its rows, or the first `count`."""
    w, h, depth, color, _, _, interlaced = struct.unpack(">IIBBBBB", data[16:29])
    if depth != 8 or color not in (2, 6) or interlaced:
        raise ValueError(f"a PNG of {depth} bits, color type {color}, interlaced {interlaced}")
    channels = 3 if color == 2 else 4
    stride, many = w * channels, h if count is None else min(h, count)
    if Image:
        flat = Image.open(io.BytesIO(data)).tobytes()
        return w, channels, [flat[y * stride:(y + 1) * stride] for y in range(many)]
    at, parts = 8, []
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        if kind == b"IDAT":
            parts.append(data[at + 8:at + 8 + size])
        at += size + 12
    raw = zlib.decompress(b"".join(parts))
    rows, above = [], bytes(stride)
    for y in range(many):
        how, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for x in range(stride):
            left = line[x - channels] if x >= channels else 0
            corner = above[x - channels] if x >= channels else 0
            if how == 1:
                line[x] = (line[x] + left) & 255
            elif how == 2:
                line[x] = (line[x] + above[x]) & 255
            elif how == 3:
                line[x] = (line[x] + (left + above[x]) // 2) & 255
            elif how == 4:
                p = left + above[x] - corner
                near = min((abs(p - left), 0, left), (abs(p - above[x]), 1, above[x]), (abs(p - corner), 2, corner))
                line[x] = (line[x] + near[2]) & 255
        rows.append(bytes(line))
        above = line
    return w, channels, rows


def read(path):
    """(width, height, rows of (r, g, b) tuples)."""
    with open(path, "rb") as f:
        w, channels, rows = packed(f.read())
    return w, len(rows), [list(zip(row[0::channels], row[1::channels], row[2::channels])) for row in rows]
