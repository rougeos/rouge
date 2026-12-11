#!/usr/bin/env python3
"""Compare two PNGs: report differing pixels and the maximum channel delta,
and write a difference image (differences amplified x8)."""
import sys
from PIL import Image, ImageChops

a = Image.open(sys.argv[1]).convert("RGBA")
b = Image.open(sys.argv[2]).convert("RGBA")
if a.size != b.size:
    print(f"size mismatch {a.size} vs {b.size}")
    sys.exit(1)
diff = ImageChops.difference(a, b)
px = list(diff.get_flattened_data() if hasattr(diff, "get_flattened_data") else diff.getdata())
n = sum(1 for p in px if max(p) > 0)
n2 = sum(1 for p in px if max(p) > 2)
mx = max(max(p) for p in px)
total = a.size[0] * a.size[1]
print(f"pixels: {total}  differing: {n} ({100*n/total:.4f}%)  differing by >2/255: {n2}  max channel delta: {mx}")
if len(sys.argv) > 3:
    diff.convert("RGB").point(lambda v: min(255, v * 8)).save(sys.argv[3])
