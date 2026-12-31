#!/usr/bin/env python3
"""Stage 6: compares two builds' folders bit for bit. Lists the files that
differ and, for an ELF file, the first section that differs. Exit 0 when the
same, 1 when not.

    python3 -I compare.py FIRST SECOND
"""
import os
import struct
import sys


def tree(root):
    return {os.path.relpath(os.path.join(folder, n), root) for folder, _, names in os.walk(root) for n in names}


def first_byte(a, b):
    """The offset of the first byte that differs, or None."""
    offset = 0
    with open(a, "rb") as f, open(b, "rb") as g:
        while True:
            x, y = f.read(1 << 20), g.read(1 << 20)
            if x != y:
                same = next((i for i, (p, q) in enumerate(zip(x, y)) if p != q), min(len(x), len(y)))
                return offset + same
            if not x:
                return None
            offset += len(x)


def sections(path):
    """[(name, offset, size)] of a 64-bit little-endian ELF file, or None."""
    with open(path, "rb") as f:
        head = f.read(64)
        if len(head) < 64 or head[:6] != b"\x7fELF\x02\x01":
            return None
        table, = struct.unpack_from("<Q", head, 0x28)
        each, count, names = struct.unpack_from("<HHH", head, 0x3a)
        if not table or each < 64:
            return None
        f.seek(table)
        raw = f.read(each * count)
        entries = [struct.unpack_from("<IIQQQQ", raw, i * each) for i in range(count)]
        f.seek(entries[names][4])
        strings = f.read(entries[names][5])
    # Type 8 (NOBITS, as .bss) holds nothing in the file.
    return [(strings[e[0]:strings.index(b"\0", e[0])].decode(), e[4], e[5]) for e in entries if e[1] not in (0, 8)]


def where(a, b):
    one, two = sections(a), sections(b)
    if one is None or two is None:
        return f"first byte {first_byte(a, b):#x}"
    other = {name: (offset, size) for name, offset, size in two}
    with open(a, "rb") as f, open(b, "rb") as g:
        for name, offset, size in sorted(one, key=lambda s: s[1]):
            if name not in other:
                return f"section {name} is only in the first"
            f.seek(offset)
            g.seek(other[name][0])
            left = max(size, other[name][1])
            at = 0
            while left > 0:
                x, y = f.read(min(1 << 20, size - at)), g.read(min(1 << 20, other[name][1] - at))
                if x != y:
                    n = next((i for i, (p, q) in enumerate(zip(x, y)) if p != q), min(len(x), len(y)))
                    return f"section {name}, {at + n:#x} bytes in (sizes {size}, {other[name][1]})"
                if not x:
                    break
                at += len(x)
                left -= len(x)
    return f"no section differs; first byte {first_byte(a, b):#x} (headers)"


def compare(one, two):
    a, b = tree(one), tree(two)
    if not a or not b:
        sys.exit("an empty folder: nothing was compared")
    lines = [f"only in the first: {n}" for n in sorted(a - b)] + [f"only in the second: {n}" for n in sorted(b - a)]
    for name in sorted(a & b):
        x, y = os.path.join(one, name), os.path.join(two, name)
        if first_byte(x, y) is not None:
            lines.append(f"differs: {name} ({os.path.getsize(x)}, {os.path.getsize(y)} bytes): {where(x, y)}")
    return lines, len(a | b)


def main(one, two):
    lines, count = compare(one, two)
    for line in lines:
        print(line)
    print(f"{count} files: " + (f"{len(lines)} differ or are on one side" if lines else "the same, bit for bit"))
    sys.exit(1 if lines else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
