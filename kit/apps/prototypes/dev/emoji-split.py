"""Dev-only trial (T131), on its branch only: not to land as it is. Keeps only some of an sbix
font's strikes, so that a large published emoji build can be measured as a smaller one; the file
made is a local trial file, never distributed. Python's standard library only.

    python3 emoji-split.py IN OUT PPEM[,PPEM...]
"""
import struct
import sys


def checksum(data: bytes) -> int:
    data += b"\0" * (-len(data) % 4)
    return sum(struct.unpack(f">{len(data) // 4}I", data)) & 0xFFFFFFFF


def main() -> None:
    src, out, keep = sys.argv[1], sys.argv[2], {int(p) for p in sys.argv[3].split(",")}
    font = open(src, "rb").read()
    flavor, count = struct.unpack(">IH", font[:6])
    tables = {}
    for i in range(count):
        tag, _, offset, length = struct.unpack(">4sIII", font[12 + 16 * i : 28 + 16 * i])
        tables[tag] = font[offset : offset + length]

    sbix = tables[b"sbix"]
    version, flags, strikes = struct.unpack(">HHI", sbix[:8])
    offsets = struct.unpack(f">{strikes}I", sbix[8 : 8 + 4 * strikes]) + (len(sbix),)
    kept = []
    for i in range(strikes):
        # A strike is self-contained: its glyph offsets count from its own start.
        strike = sbix[offsets[i] : offsets[i + 1]]
        if struct.unpack(">H", strike[:2])[0] in keep:
            kept.append(strike + b"\0" * (-len(strike) % 4))
    head = struct.pack(">HHI", version, flags, len(kept))
    at = 8 + 4 * len(kept)
    table = bytearray(head)
    for s in kept:
        table += struct.pack(">I", at)
        at += len(s)
    for s in kept:
        table += s
    tables[b"sbix"] = bytes(table)

    tags = sorted(tables)
    n = len(tags)
    search = 1 << (n.bit_length() - 1)
    header = struct.pack(">IHHHH", flavor, n, search * 16, search.bit_length() - 1, n * 16 - search * 16)
    at = 12 + 16 * n
    records, body = b"", b""
    head_at = None
    for tag in tags:
        data = tables[tag]
        if tag == b"head":
            data = data[:8] + b"\0\0\0\0" + data[12:]
            tables[tag] = data
            head_at = at
        records += struct.pack(">4sIII", tag, checksum(data), at, len(data))
        padded = data + b"\0" * (-len(data) % 4)
        body += padded
        at += len(padded)
    whole = bytearray(header + records + body)
    if head_at is not None:
        whole[head_at + 8 : head_at + 12] = struct.pack(">I", (0xB1B0AFBA - checksum(bytes(whole))) & 0xFFFFFFFF)
    open(out, "wb").write(whole)
    print(f"{out}: {len(kept)} of {strikes} strikes kept, {len(whole)} bytes")


main()
