#!/usr/bin/env python3
"""Generated documents for Preview's installed check (T103): PNG and a three-page PDF. Standard
library only. The JPEG is made from `photo.png` by the caller's own tool and committed beside them."""
import struct
import sys
import zlib


def png(path, width, height, pixel):
    rows = b"".join(b"\0" + b"".join(bytes(pixel(x, y)) for x in range(width)) for y in range(height))

    def chunk(name, data):
        return struct.pack(">I", len(data)) + name + data + struct.pack(">I", zlib.crc32(name + data) & 0xffffffff)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(rows, 9)) + chunk(b"IEND", b""))


def quarters(colors, width, height):
    return lambda x, y: (255, 255, 255) if x < 12 or y < 12 or x >= width - 12 or y >= height - 12 else \
        colors[(x >= width // 2) + 2 * (y >= height // 2)]


def pdf(path, sizes):
    """One page for each size, with as many black bars as the page's number and a colored frame."""
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", None,
               "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    kids = []
    for number, (w, h) in enumerate(sizes, 1):
        color = ["0.8 0.1 0.1", "0.1 0.5 0.1", "0.1 0.2 0.8"][(number - 1) % 3]
        draw = f"{color} RG 12 w 20 20 {w - 40} {h - 40} re S 0 g " + "".join(
            f"{80 + 70 * i} {h - 220} 40 120 re f " for i in range(number)) + \
            f"BT /F1 48 Tf 80 {h - 300} Td (Page {number} of {len(sizes)}) Tj ET"
        page, content = len(objects) + 1, len(objects) + 2
        kids.append(f"{page} 0 R")
        objects.append(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] /Contents {content} 0 R "
                       "/Resources << /Font << /F1 3 0 R >> >> >>")
        objects.append(f"<< /Length {len(draw)} >>\nstream\n{draw}\nendstream")
    objects[1] = f"<< /Type /Pages /Kids [{' '.join(kids)}] /Count {len(kids)} >>"
    out, offsets = b"%PDF-1.4\n", []
    for n, body in enumerate(objects, 1):
        offsets.append(len(out))
        out += f"{n} 0 obj\n{body}\nendobj\n".encode()
    table = len(out)
    out += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n".encode()
    out += b"".join(f"{o:010d} 00000 n \n".encode() for o in offsets)
    out += f"trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n".encode()
    with open(path, "wb") as f:
        f.write(out)


if __name__ == "__main__":
    folder = sys.argv[1]
    png(f"{folder}/photo.png", 640, 400, quarters([(200, 40, 40), (40, 150, 60), (40, 70, 200), (240, 190, 30)], 640, 400))
    png(f"{folder}/tall.png", 300, 500, quarters([(120, 40, 160), (0, 150, 150), (90, 90, 90), (230, 110, 20)], 300, 500))
    pdf(f"{folder}/pages.pdf", [(612, 792), (612, 792), (612, 792)])
    pdf(f"{folder}/wide.pdf", [(792, 612)])
