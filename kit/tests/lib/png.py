"""A picture's pixels without PIL, which the macOS runner's Python does not have. For the PNG files
grim and the inspect interface's `snapshot` write: 8 bits a channel, not interlaced."""
import struct, zlib


def read(path):
    """(width, height, rows of (r, g, b) tuples)."""
    data = open(path, "rb").read()
    at, packed, w, h, channels = 8, b"", 0, 0, 0
    while at < len(data):
        size, kind = struct.unpack(">I4s", data[at:at + 8])
        body = data[at + 8:at + 8 + size]
        if kind == b"IHDR":
            w, h, depth, color, _, _, interlaced = struct.unpack(">IIBBBBB", body)
            if depth != 8 or color not in (2, 6) or interlaced:
                raise ValueError(f"{path}: {depth} bits, color type {color}, interlaced {interlaced}")
            channels = 3 if color == 2 else 4
        elif kind == b"IDAT":
            packed += body
        at += size + 12
    raw, stride = zlib.decompress(packed), w * channels
    rows, above = [], bytearray(stride)
    for y in range(h):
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
        rows.append([tuple(line[x:x + 3]) for x in range(0, stride, channels)])
        above = line
    return w, h, rows
