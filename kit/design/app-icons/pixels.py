#!/usr/bin/env python3
"""Writes the approved icons of this folder as pixels, for the canvas entries that show them: a canvas
decodes no icon file (packages/components/canvas/approvedIcons.ts).

    RESVG=<resvg 0.50> python3 pixels.py

Run it again when a drawing changes. Each picture is RGBA, deflated, in base64. The file says the SHA-256 of
each drawing it was written from, which a test compares with the drawings as they are
(packages/components/test/approved-icons.test.mjs).
"""
import base64, glob, hashlib, os, zlib

from check import HERE, draw

OUT = os.path.join(HERE, "..", "..", "packages", "components", "canvas", "approvedIconPixels.ts")
# The largest, for every place; the others, to compare an icon decoded at its own size with one drawn smaller.
SIDES = (128, 48, 36, 22)

lines = ["// Written by kit/design/app-icons/pixels.py from the drawings there. Do not edit.", "",
         "export const APPROVED_ICON_PIXELS = {"]
for path in sorted(glob.glob(os.path.join(HERE, "com.rougeos.*.svg"))):
    name, svg = os.path.basename(path).split(".")[2], open(path).read()
    lines.append(f"  // sha256 {hashlib.sha256(svg.encode()).hexdigest()} {os.path.basename(path)}")
    lines.append(f"  {name}: {{")
    for side in SIDES:
        lines.append(f'    {side}: "{base64.b64encode(zlib.compress(draw(svg, side), 9)).decode()}",')
    lines.append("  },")
lines.append("};")
os.makedirs(os.path.dirname(OUT), exist_ok=True)
open(OUT, "w").write("\n".join(lines) + "\n")
print(f"PASS: {os.path.getsize(OUT)} bytes written")
