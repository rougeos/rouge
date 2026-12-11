#!/usr/bin/env python3
"""Make a contact sheet from frame PNGs: contact_sheet.py OUT.png CROP(x,y,w,h) COLS FRAME..."""
import sys
from PIL import Image, ImageDraw

out, crop, cols = sys.argv[1], [int(v) for v in sys.argv[2].split(",")], int(sys.argv[3])
frames = sys.argv[4:]
x, y, w, h = crop
scale = 0.5
tw, th = int(w * scale), int(h * scale)
rows = (len(frames) + cols - 1) // cols
sheet = Image.new("RGB", (cols * tw, rows * (th + 16)), (20, 20, 20))
d = ImageDraw.Draw(sheet)
for i, f in enumerate(frames):
    im = Image.open(f).convert("RGB").crop((x, y, x + w, y + h)).resize((tw, th))
    cx, cy = (i % cols) * tw, (i // cols) * (th + 16)
    sheet.paste(im, (cx, cy + 16))
    d.text((cx + 4, cy + 2), f.rsplit("/", 1)[-1], fill=(220, 220, 220))
sheet.save(out)
