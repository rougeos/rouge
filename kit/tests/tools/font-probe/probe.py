#!/usr/bin/env python3
"""The font probe (T251): which face a kit app draws each script in, on the machine it runs on.

It starts the probe app (packages/components/test/app/fontProbe.tsx, built to a bundle) once as an
app starts, with our own fonts as the interface font, and takes a picture of each line
(fp-<key>-<weight>, lines.json beside this file). Then, for every candidate face, it starts the app
again with that one face as the interface font and takes the same pictures: a line drawn in that
face directly. A line's face is the candidate whose ink equals the first run's, pixel for pixel. The
renderer is not asked anything, so the probe reads any pin the same way.

The candidates for a line: every upright, normal-width, proportional face that covers all of the
line's characters (fc-list) and is in a file holding a face of one of the first families
fontconfig sorts for the line's characters (fc-match -s, with the language the renderer gives the
line: ja for kana, ko for Hangul, zh-CN for Han alone when no language is set), or of the family
we intend (lines.json). A face inside a collection (.ttc) is copied out to a file of its own.

It needs python3, node, fc-list and fc-match, and a Wayland session the app can open a window in.
No Pillow: the pictures are read here.

    probe.py --bundle dist/fontProbe.mjs --out DIR [--cli kit-react.mjs] [--jobs 4]
             [--interface-fonts A.ttf:B.ttf] [--code-fonts C.ttf]

Writes DIR/report.txt (one row a line and weight), DIR/report.json, DIR/page.png (the first run's
window) and DIR/lines/*.png (each line as first drawn). Exit status 0 when every line was named,
1 otherwise."""
import argparse
import json
import os
import shutil
import socket
import struct
import subprocess
import sys
import time
import zlib
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
LINES = json.load(open(os.path.join(HERE, "lines.json"), encoding="utf-8"))
WEIGHTS = (400, 500, 600)
# The language the renderer shapes and falls back in for each line when the app sets none
# (rune-text fonts/language.rs: of_text).
LANG = {"ja": "ja", "zh-hans": "zh-CN", "zh-hant": "zh-CN", "ko": "ko"}
# Characters no font is asked for (joiners, variation selectors): left out of the coverage query.
NO_FONT = {0x200D, 0xFE0E, 0xFE0F}
SIZE = "880x1060"
FAMILIES_SORTED = 4


# ---- The app and its inspect socket.

def line_call(path, req, timeout=30):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    buf = b""
    while b"\n" not in buf:
        c = s.recv(1 << 20)
        if not c:
            break
        buf += c
    s.close()
    return json.loads(buf.split(b"\n", 1)[0])


class App:
    """One start of the probe app, with `fonts` as its interface font files (None: as given)."""

    def __init__(self, args, appdir, run_dir, name, fonts):
        os.makedirs(run_dir, exist_ok=True)
        self.sock = os.path.join(run_dir, f"{name}.sock")
        if os.path.exists(self.sock):
            os.remove(self.sock)
        env = dict(os.environ, KIT_INSPECT=self.sock, KIT_TITLE=f"font-probe {name}")
        if args.interface_fonts:
            env["KIT_FONT_INTERFACE"] = args.interface_fonts
        if args.code_fonts:
            env["KIT_FONT_CODE"] = args.code_fonts
        if fonts is not None:
            env["KIT_FONT_INTERFACE"] = fonts
        self.err_path = os.path.join(run_dir, f"{name}.err")
        self.err = open(self.err_path, "w")
        self.p = subprocess.Popen([args.node, args.cli, "start", "--app", appdir, "--size", SIZE],
                                  env=env, stdout=subprocess.DEVNULL, stderr=self.err)

    def call(self, op, wait=30, **kw):
        r = line_call(self.sock, dict(op=op, **kw), wait)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r["ok"]

    def ready(self, timeout=60):
        end = time.time() + timeout
        while time.time() < end:
            if self.p.poll() is not None:
                raise RuntimeError("the app ended: " + open(self.err_path).read()[-1500:])
            if os.path.exists(self.sock):
                try:
                    self.call("idle", wait=15, timeout=10)
                    time.sleep(0.3)
                    self.call("idle", wait=15, timeout=10)
                    return
                except (OSError, RuntimeError, ValueError):
                    pass
            time.sleep(0.05)
        raise RuntimeError("the app did not answer: " + open(self.err_path).read()[-1500:])

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()
            self.p.wait()
        self.err.close()


def find(node, id):
    if isinstance(node, dict):
        if node.get("id") == id:
            return node
        for c in node.get("children", []):
            r = find(c, id)
            if r:
                return r
    return None


def pictures(app, ids, out_dir):
    """Each line's picture: its box widened for overhanging ink, as (width, height, bpp, rows)."""
    tree = app.call("tree")
    out = {}
    for id in ids:
        n = find(tree, id)
        if not n:
            continue
        x, y, w, h = n["bounds"]
        path = os.path.join(out_dir, f"{id}.png")
        app.call("snapshot", path=path, rect=[max(0, x - 4), max(0, y - 8), w + 48, h + 16])
        out[id] = read_png(path)
    return out


# ---- Pictures, read without Pillow.

def read_png(path):
    d = open(path, "rb").read()
    i, idat, w = 8, b"", 0
    while i < len(d):
        n, t = struct.unpack(">I4s", d[i:i + 8])
        c = d[i + 8:i + 8 + n]
        if t == b"IHDR":
            w, h, depth, ct = struct.unpack(">IIBB", c[:10])
            if depth != 8:
                raise ValueError(f"{path}: {depth} bits a channel")
        elif t == b"IDAT":
            idat += c
        i += 12 + n
    bpp = {6: 4, 2: 3, 0: 1, 4: 2}[ct]
    raw = zlib.decompress(idat)
    stride = w * bpp
    rows, prev, p = [], bytearray(stride), 0
    for _ in range(h):
        f, line = raw[p], bytearray(raw[p + 1:p + 1 + stride])
        p += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b = prev[x]
            c = prev[x - bpp] if x >= bpp else 0
            if f == 1:
                line[x] = (line[x] + a) & 255
            elif f == 2:
                line[x] = (line[x] + b) & 255
            elif f == 3:
                line[x] = (line[x] + (a + b) // 2) & 255
            elif f == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line))
        prev = line
    return w, h, bpp, rows


def ink(pic):
    """The picture cut to its ink: everything unlike its top-left pixel."""
    w, h, bpp, rows = pic
    bg = rows[0][:bpp]
    ys, x0, x1 = [], w, -1
    for y, r in enumerate(rows):
        xs = [x for x in range(w) if r[x * bpp:x * bpp + bpp] != bg]
        if xs:
            ys.append(y)
            x0, x1 = min(x0, xs[0]), max(x1, xs[-1])
    if not ys:
        return (0, 0, b"")
    return (x1 - x0 + 1, ys[-1] - ys[0] + 1,
            b"".join(rows[y][x0 * bpp:(x1 + 1) * bpp] for y in range(ys[0], ys[-1] + 1)))


def difference(a, b):
    """0 when the two inks are the same pixels; the mean channel difference (0 to 1) when they are
    the same size; 1 when they are not."""
    if a[:2] != b[:2] or not a[2]:
        return 1.0
    if a[2] == b[2]:
        return 0.0
    return sum(abs(p - q) for p, q in zip(a[2], b[2])) / (255 * len(a[2]))


# ---- Faces: what covers a line, and what fontconfig would give.

def charset(text):
    return " ".join(f"{ord(c):x}" for c in sorted(set(text)) if ord(c) not in NO_FONT and not c.isspace())


def fc(args):
    return subprocess.run(args, capture_output=True, text=True, check=False).stdout


FORMAT = "%{file}\t%{index}\t%{family[0]}\t%{style[0]}\t%{weight}\t%{width}\t%{slant}\t%{spacing}\n"


def faces_covering(text):
    out = []
    for line in fc(["fc-list", "--format", FORMAT, f":charset={charset(text)}"]).splitlines():
        p = line.split("\t")
        if len(p) < 8:
            continue
        out.append({"file": p[0], "index": int(p[1] or 0), "family": p[2], "style": p[3],
                    "weight": p[4], "width": p[5], "slant": p[6], "spacing": p[7]})
    return out


def fontconfig_says(key, text):
    pat = f":charset={charset(text)}" + (f":lang={LANG[key]}" if key in LANG else "")
    first = fc(["fc-match", "--format", "%{family[0]}\t%{style[0]}\t%{file}\t%{index}", pat]).strip()
    sort = fc(["fc-match", "-s", "--format", "%{family[0]}\n", pat]).splitlines()
    families = []
    for f in sort:
        if f and f not in families:
            families.append(f)
    return pat, first, families


def upright(face):
    # fontconfig's scale: slant 0 roman, width 100 normal, spacing 100 or 90 mono or dual.
    return face["slant"] in ("", "0") and face["width"] in ("", "100") and face["spacing"] not in ("90", "100")


def face_file(face, dir):
    """A file holding just this face: the file itself, or the face copied out of a collection."""
    path, index = face["file"], face["index"]
    with open(path, "rb") as f:
        data = f.read()
    if data[:4] != b"ttcf":
        return path
    off = struct.unpack(">I", data[12 + 4 * index:16 + 4 * index])[0]
    version, count = struct.unpack(">IH", data[off:off + 6])
    recs = [struct.unpack(">4sIII", data[off + 12 + 16 * i:off + 28 + 16 * i]) for i in range(count)]
    p = 1
    while p * 2 <= count:
        p *= 2
    head = struct.pack(">IHHHH", version, count, p * 16, p.bit_length() - 1, count * 16 - p * 16)
    at = 12 + 16 * count
    table_dir, body = b"", b""
    for tag, check, o, n in recs:
        table_dir += struct.pack(">4sIII", tag, check, at + len(body), n)
        body += data[o:o + n] + b"\0" * (-n % 4)
    name = f"{os.path.basename(path)}-{index}.otf"
    out = os.path.join(dir, name)
    with open(out, "wb") as f:
        f.write(head + table_dir + body)
    return out


# ---- The run.

def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--bundle", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--cli", default=os.path.join(KIT, "packages", "cli", "node", "cli.mjs"))
    ap.add_argument("--node", default=shutil.which("node") or "node")
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--interface-fonts", default=None)
    ap.add_argument("--code-fonts", default=None)
    args = ap.parse_args()

    out = os.path.abspath(args.out)
    shutil.rmtree(out, ignore_errors=True)
    appdir, runs, faces_dir, lines_dir = (os.path.join(out, d) for d in ("app", "runs", "faces", "lines"))
    for d in (os.path.join(appdir, "dist"), runs, faces_dir, lines_dir):
        os.makedirs(d)
    shutil.copy(args.bundle, os.path.join(appdir, "dist", "app.mjs"))
    with open(os.path.join(appdir, "package.json"), "w") as f:
        json.dump({"name": "font-probe", "private": True, "type": "module"}, f)

    ids = [f"fp-{l['key']}-{w}" for l in LINES for w in WEIGHTS]

    # The candidates, by line.
    by_line, candidates, said = {}, {}, {}
    for l in LINES:
        pat, first, families = fontconfig_says(l["key"], l["text"])
        said[l["key"]] = {"pattern": pat, "first": first, "sorted": families[:8]}
        covering = [f for f in faces_covering(l["text"]) if upright(f)]
        wanted = set(families[:FAMILIES_SORTED]) | {l["intended"]}
        files = {f["file"] for f in covering if f["family"] in wanted}
        mine = [f for f in covering if f["file"] in files]
        by_line[l["key"]] = mine
        for f in mine:
            candidates.setdefault((f["file"], f["index"]), f)

    print(f"font-probe: {len(candidates)} candidate faces for {len(LINES)} lines", flush=True)
    # Which run drew which face (runs/face-<n>/<line>.png).
    json.dump([dict(f, run=n) for n, f in enumerate(candidates.values())], open(os.path.join(out, "faces.json"), "w"), indent=1)

    # The app as it starts.
    first = App(args, appdir, runs, "as-started", None)
    try:
        first.ready()
        first.call("snapshot", path=os.path.join(out, "page.png"))
        drawn = pictures(first, ids + [f"fp-mixed-{w}" for w in WEIGHTS], lines_dir)
    finally:
        first.stop()
    drawn_ink = {id: ink(p) for id, p in drawn.items()}

    # Each candidate face as the interface font.
    def try_face(item):
        n, ((path, index), face) = item
        lines = [l["key"] for l in LINES if any((f["file"], f["index"]) == (path, index) for f in by_line[l["key"]])]
        mine = [f"fp-{k}-{w}" for k in lines for w in WEIGHTS]
        file = face_file(face, faces_dir)
        app = App(args, appdir, runs, f"face-{n}", file)
        try:
            app.ready()
            d = os.path.join(runs, f"face-{n}")
            os.makedirs(d, exist_ok=True)
            pics = pictures(app, mine, d)
        except RuntimeError as e:
            print(f"font-probe: {face['family']} {face['style']}: {e}", flush=True)
            return face, {}
        finally:
            app.stop()
        return face, {id: difference(drawn_ink[id], ink(p)) for id, p in pics.items() if id in drawn_ink}

    scores = {id: [] for id in ids}
    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        for face, got in pool.map(try_face, enumerate(candidates.items())):
            for id, s in got.items():
                scores[id].append((s, face))

    # The report.
    rows, report, named = [], [], 0
    for l in LINES:
        for w in WEIGHTS:
            id = f"fp-{l['key']}-{w}"
            ranked = sorted(scores[id], key=lambda t: t[0])
            best = ranked[0] if ranked else None
            exact = bool(best) and best[0] == 0.0
            named += exact
            face = best[1] if best else None
            drawn_in = f"{face['family']} {face['style']} ({face['weight']})" if face else "nothing tried"
            report.append({"line": l["key"], "weight": w, "drawn": face, "exact": exact,
                           "difference": best[0] if best else None, "intended": l["intended"],
                           "fontconfig": said[l["key"]],
                           "closest": [[f["family"] + " " + f["style"], os.path.basename(f["file"]), f["index"], round(s, 4)]
                                       for s, f in ranked[:4]]})
            rows.append((l["name"], str(w), drawn_in + ("" if exact else f" [closest, {best[0]:.3f}]" if best else ""),
                         os.path.basename(face["file"]) + (f"#{face['index']}" if face and face["index"] else "") if face else "",
                         said[l["key"]]["first"].split("\t")[0], l["intended"]))
    head = ("line", "weight", "drawn in", "file", "fontconfig's first", "intended")
    widths = [max(len(r[i]) for r in rows + [head]) for i in range(len(head))]
    text = "\n".join("  ".join(c.ljust(widths[i]) for i, c in enumerate(r)) for r in [head] + rows)
    fcv = fc(["fc-match", "--version"]).strip() or fc(["fc-list", "--version"]).strip()
    text += f"\n\n{named} of {len(rows)} lines named exactly; {len(candidates)} faces tried; {fcv}\n"
    for l in LINES:
        s = said[l["key"]]
        text += f"fontconfig, {l['key']} ({s['pattern'][:60]}...): {s['first']}; sorted: {', '.join(s['sorted'][:6])}\n"
    open(os.path.join(out, "report.txt"), "w").write(text)
    json.dump({"rows": report, "faces_tried": len(candidates)}, open(os.path.join(out, "report.json"), "w"), indent=1)
    print(text, flush=True)
    return 0 if named == len(rows) else 1


if __name__ == "__main__":
    sys.exit(main())
