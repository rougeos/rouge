"""Compare the builder-chain and styled! renders of the Rune demo: pixels (count of differing
pixels, largest channel difference) and element trees (after dropping nothing: the trees must be
equal as JSON, else the first differing paths are listed).

    python3 -I dev/rust_compare.py SHOTS_DIR RESULTS_DIR
"""
import json, os, sys
from PIL import Image, ImageChops

shots, results = sys.argv[1], sys.argv[2]
out = {}


def diff_paths(a, b, path="", acc=None):
    acc = [] if acc is None else acc
    if len(acc) >= 12:
        return acc
    if type(a) is not type(b):
        acc.append(f"{path}: {json.dumps(a)[:80]} != {json.dumps(b)[:80]}")
    elif isinstance(a, dict):
        for k in sorted(set(a) | set(b)):
            if k not in a or k not in b:
                acc.append(f"{path}/{k}: only in {'builder' if k in a else 'styled'}")
            else:
                diff_paths(a[k], b[k], f"{path}/{k}", acc)
    elif isinstance(a, list):
        if len(a) != len(b):
            acc.append(f"{path}: {len(a)} items != {len(b)}")
        for i, (x, y) in enumerate(zip(a, b)):
            diff_paths(x, y, f"{path}[{i}]", acc)
    elif a != b:
        acc.append(f"{path}: {json.dumps(a)[:80]} != {json.dumps(b)[:80]}")
    return acc


names = sorted({f.rsplit("-", 1)[0] for f in os.listdir(shots) if f.endswith(".png")})
os.makedirs(os.path.join(results, "rust-render"), exist_ok=True)
for n in names:
    a = Image.open(os.path.join(shots, f"{n}-builder.png")).convert("RGBA")
    b = Image.open(os.path.join(shots, f"{n}-styled.png")).convert("RGBA")
    d = ImageChops.difference(a, b)
    px = sum(1 for p in d.getdata() if any(p))
    mx = max(max(ch) for ch in (d.getextrema()))
    entry = {"size": a.size, "pixels_differing": px, "max_channel_difference": mx}
    if px:
        d.point(lambda v: 255 if v else 0).save(os.path.join(results, "rust-render", f"{n}-diff.png"))
    ta = json.load(open(os.path.join(shots, f"{n}-builder.json")))
    tb = json.load(open(os.path.join(shots, f"{n}-styled.json")))
    dp = diff_paths(ta, tb)
    entry["tree_equal"] = not dp
    entry["tree_differences"] = dp
    out[n] = entry
    print(n, json.dumps(entry))
json.dump(out, open(os.path.join(results, "rust-render.json"), "w"), indent=1)
