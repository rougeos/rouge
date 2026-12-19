"""Reads toolbar-spacing.mjs's lines on stdin: for each candidate, the ink rows of the pair's
picture (against its top start corner, as toolbar_title.py does), the gap from the title's ink
bottom to the subtitle's ink top, and the pair's ink centre against the controls' centre, in
points; and the layout gap (subtitle cap top minus title baseline)."""
import json, sys
from PIL import Image

for line in sys.stdin:
    if not line.startswith("{"):
        continue
    r = json.loads(line)
    img = Image.open(r["path"]).convert("RGB")
    px = img.load()
    bg = px[1, 1]
    rows = [y for y in range(img.height) if max(sum(abs(a - b) for a, b in zip(px[x, y], bg)) for x in range(img.width)) > 24]
    runs = []
    for y in rows:
        if runs and y == runs[-1][1] + 1:
            runs[-1][1] = y
        else:
            runs.append([y, y])
    s, g = r["scale"], r["group"]
    out = {"id": r["id"], "scale": s, "fonts": [t["font"] for t in r["texts"]]}
    if len(r["texts"]) >= 2:
        out["layout_gap"] = round(r["texts"][1]["capTop"] - r["texts"][0]["baseline"], 2)
    if len(runs) >= 2:
        out["ink_gap"] = round((runs[-1][0] - runs[0][1] - 1) / s, 2)
    if runs and r.get("control"):
        top, bottom = g[1] + runs[0][0] / s, g[1] + (runs[-1][1] + 1) / s
        c = r["control"]
        out["pair_ink"] = round(bottom - top, 2)
        out["centre_off"] = round((top + bottom) / 2 - (c[1] + c[3] / 2), 2)
    print(json.dumps(out))
