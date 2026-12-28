#!/usr/bin/env python3
"""Checks the app icons of this folder against the rules of ../app-icons.md that a program can judge.

    RESVG=<resvg 0.50> python3 check.py [icon.svg ...]

For each icon: its name is an app id; its canvas is 1024 square; it uses only the allowed SVG features and every
reference resolves; it draws at 16, 32, 64 and 128 at scales 1 and 2, inside its tile and clear outside it; its
symbol is centered (rule 10); and no two translucent layers of one role meet (rule 9). Exits 1 if one fails.
What it cannot judge is whether an icon is good: that is looked at.
"""
import os, re, subprocess, sys, tempfile, zlib
import xml.etree.ElementTree as ET

NS = "http://www.w3.org/2000/svg"
ET.register_namespace("", NS)
RESVG = os.environ.get("RESVG", "resvg")
HERE = os.path.dirname(os.path.abspath(__file__))
ELEMENTS = set("svg defs g path rect circle ellipse linearGradient radialGradient stop clipPath mask filter "
               "feGaussianBlur feOffset feFlood feComposite feMerge feMergeNode".split())
NOT_ALLOWED = {"style", "class", "stroke-dasharray", "fr", "mix-blend-mode", "href", "{http://www.w3.org/1999/xlink}href"}
MAX_FILTERS = 4
POINT = 2  # of 65,536 pixels: a globe's meridians, and their shadows, meet at its pole; a layer drawn twice meets on thousands
SIZES = sorted({s * k for s in (16, 32, 64, 128) for k in (1, 2)})
tag = lambda e: e.tag.split("}")[-1]


def png(path):
    """The pixels of an 8-bit RGBA PNG, as resvg writes them: (side, bytes)."""
    b = open(path, "rb").read(); at, data = 8, b""
    while at < len(b):
        n, kind = int.from_bytes(b[at:at + 4], "big"), b[at + 4:at + 8]
        if kind == b"IHDR": w, h, depth, color = *(int.from_bytes(b[at + 8 + i:at + 12 + i], "big") for i in (0, 4)), b[at + 16], b[at + 17]
        if kind == b"IDAT": data += b[at + 8:at + 8 + n]
        at += n + 12
    assert (depth, color) == (8, 6) and w == h, f"{path}: not a square 8-bit RGBA picture"
    raw, row, out, at = zlib.decompress(data), w * 4, bytearray(), 0
    above = bytes(row)
    for _ in range(h):
        f, line = raw[at], bytearray(raw[at + 1:at + 1 + row]); at += row + 1
        for i in range(row):
            a, c = (line[i - 4], above[i - 4]) if i > 3 else (0, 0); u = above[i]
            if f == 1: line[i] = (line[i] + a) & 255
            elif f == 2: line[i] = (line[i] + u) & 255
            elif f == 3: line[i] = (line[i] + (a + u) // 2) & 255
            elif f == 4:
                p = a + u - c; d = (abs(p - a), abs(p - u), abs(p - c))
                line[i] = (line[i] + (a if d[0] <= d[1] and d[0] <= d[2] else u if d[1] <= d[2] else c)) & 255
        out += line; above = bytes(line)
    return w, bytes(out)


def draw(svg, side):
    with tempfile.TemporaryDirectory() as t:
        open(t + "/x.svg", "w").write(svg)
        subprocess.run([RESVG, "-w", str(side), "-h", str(side), t + "/x.svg", t + "/x.png"], check=True, capture_output=True)
        return png(t + "/x.png")[1]


text = lambda root: ET.tostring(root, encoding="unicode")


def features(root):
    bad, ids = [], [e.get("id") for e in root.iter() if e.get("id")]
    for e in root.iter():
        if not isinstance(e.tag, str): continue
        if tag(e) not in ELEMENTS: bad.append(f"<{tag(e)}>")
        bad += [f"{a} on <{tag(e)}>" for a in e.attrib if a in NOT_ALLOWED]
        bad += [f"{a}=objectBoundingBox" for a, v in e.attrib.items() if v == "objectBoundingBox"]
        if tag(e) in ("linearGradient", "radialGradient", "filter"):
            unit = "filterUnits" if tag(e) == "filter" else "gradientUnits"
            if e.get(unit) != "userSpaceOnUse": bad.append(f"<{tag(e)} id={e.get('id')}> without {unit}=userSpaceOnUse")
    used = set(re.findall(r"url\(#([^)]+)\)", text(root)))
    bad += [f"#{i} is not there" for i in sorted(used - set(ids))] + [f"id {i} twice" for i in sorted({i for i in ids if ids.count(i) > 1})]
    n = sum(1 for e in root.iter() if tag(e) == "filter")
    if n > MAX_FILTERS: bad.append(f"{n} filters")
    if (root.get("width"), root.get("height"), root.get("viewBox")) != ("1024", "1024", "0 0 1024 1024"): bad.append("the canvas is not 1024 square")
    return bad


def sizes(svg):
    """Drawn at each size: the corners clear, the middle of each side of the tile solid."""
    bad = []
    for s in SIZES:
        p = draw(svg, s); a = lambda x, y: p[4 * (int(y * s) * s + int(x * s)) + 3]
        if any(a(x, y) for x in (0, 1 - 1 / s) for y in (0, 1 - 1 / s)): bad.append(f"{s} px: a corner of the canvas is not clear")
        if min(a(.5, .15), a(.15, .5), a(.85, .5), a(.5, .85)) < 255: bad.append(f"{s} px: the tile is not solid")
    return bad


def centering(root):
    """The symbol's silhouette is its cast shadow's shape without the blur. The middle of its box and the center of
    its mass (holes filled), from the tile's center, in units of the canvas."""
    parent = {c: p for p in root.iter() for c in p}
    e = next(e for e in root.iter() if re.search(r"#[a-z]+-(symbol-|cast-)?shadow\)", e.get("filter", "")))
    shapes = "".join(text(c) for c in e) if tag(e) == "g" else f'<path d="{e.get("d")}"/>'
    if tag(e) != "g" and e.get("transform"): shapes = f'<g transform="{e.get("transform")}">{shapes}</g>'
    p = e if tag(e) == "g" else parent[e]
    while p is not root:
        if p.get("transform"): shapes = f'<g transform="{p.get("transform")}">{shapes}</g>'
        p = parent[p]
    s = 256; a = draw(f'<svg xmlns="{NS}" width="1024" height="1024" viewBox="0 0 1024 1024">{re.sub(r" (fill|opacity)=.[^ >]*", "", shapes)}</svg>', s)[3::4]
    outside, todo = bytearray(s * s), [0]; outside[0] = 1
    while todo:
        i = todo.pop(); x = i % s
        for j in ([i - 1] if x else []) + ([i + 1] if x < s - 1 else []) + ([i - s] if i >= s else []) + ([i + s] if i < s * s - s else []):
            if not outside[j] and a[j] < 128: outside[j] = 1; todo.append(j)
    ins = [i for i in range(s * s) if not outside[i]]; xs, ys, k = [i % s for i in ins], [i // s for i in ins], 1024 / s
    box = [((min(v) + max(v) + 1) / 2) * k - 512 for v in (xs, ys)]; mass = [(sum(v) / len(v) + .5) * k - 512 for v in (xs, ys)]
    mid = [(b + m) / 2 for b, m in zip(box, mass)]
    bad = [f"off center: box {box[0]:+.0f}, {box[1]:+.0f}, mass {mass[0]:+.0f}, {mass[1]:+.0f}"] if max(map(abs, mid)) > 12 or max(map(abs, box)) > 20 else []
    return bad, box, mass


def role(e):
    m = re.search(r"#[a-z]+-(.*)\)", e.get("filter", ""))
    return m.group(1) if m else " ".join(e.get(a, "") for a in ("fill", "stroke", "opacity", "fill-opacity"))


def overlaps(root):
    """Two translucent layers of one role whose visible effects meet. A layer's effect is what changes when it is taken out."""
    clear = {g.get("id") for g in root.iter() if "Gradient" in tag(g) and any(float(s.get("stop-opacity", 1)) < 1 for s in g)}
    def translucent(e):
        return any(float(e.get(a, 1)) < 1 for a in ("opacity", "fill-opacity", "stroke-opacity")) or e.get("filter") or (
            tag(e) != "g" and any(re.sub(r"url\(#(.*)\)", r"\1", e.get(a, "")) in clear for a in ("fill", "stroke")))
    layers = []
    def walk(e, inside):
        for c in e:
            if tag(c) not in ("g", "path", "rect", "circle", "ellipse"): continue
            t = translucent(c) and not inside
            if t: layers.append((c, e))
            walk(c, inside or t)
    walk(root, False)
    s = 256; full = draw(text(root), s); seen = []
    for c, p in layers:
        i = list(p).index(c); p.remove(c); rest = draw(text(root), s); p.insert(i, c)
        seen.append((role(c), {k // 4 for k in range(len(full)) if abs(full[k] - rest[k]) > 3}))
    return [f"two layers of {a[0]} meet on {len(a[1] & b[1])} pixels" for i, a in enumerate(seen) for b in seen[i + 1:] if a[0] == b[0] and len(a[1] & b[1]) > POINT]


def main():
    failed = 0
    for f in sys.argv[1:] or sorted(os.path.join(HERE, n) for n in os.listdir(HERE) if n.endswith(".svg")):
        name, svg = os.path.basename(f)[:-4], open(f).read(); root = ET.fromstring(svg)
        bad = [] if re.fullmatch(r"com\.rougeos\.[A-Z][A-Za-z]*", name) else ["its name is not an app id"]
        off, box, mass = centering(root)
        bad += features(root) + sizes(svg) + off + overlaps(root); failed += bool(bad)
        print(f"{'FAIL' if bad else 'ok  '} {name:24s} box {box[0]:+3.0f}, {box[1]:+3.0f}   mass {mass[0]:+3.0f}, {mass[1]:+3.0f}" + "".join(f"\n       {b}" for b in bad), flush=True)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
