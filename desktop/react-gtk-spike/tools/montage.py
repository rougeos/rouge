#!/usr/bin/env python3
"""Tile screenshots into one image for review: montage.py OUT.png IN1.png IN2.png ..."""
import sys
from PIL import Image
out, fs = sys.argv[1], sys.argv[2:]
W, H, cols = 400, 300, 4
ims = [Image.open(f).convert("RGB").resize((W, H)) for f in fs]
m = Image.new("RGB", (cols * W, ((len(ims) + cols - 1) // cols) * H), "white")
for i, im in enumerate(ims):
    m.paste(im, ((i % cols) * W, (i // cols) * H))
m.save(out)
