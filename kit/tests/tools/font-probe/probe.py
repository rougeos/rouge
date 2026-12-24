#!/usr/bin/env python3
"""The font probe (T251): which face a kit app draws each script in, on the machine it runs on.

It starts the probe app (packages/components/test/app/fontProbe.tsx, built to a bundle) once as an
app starts, with our own fonts as the interface font, and takes a picture of each line
(fp-<key>-<weight>, lines.json beside this file). Then, for every candidate face, it starts the app
again with a fontconfig that holds that one face and nothing else, and takes the same pictures: a
line drawn the way the first run drew it, by the renderer's fallback, in the only face it can find.
A line's face is the candidate whose ink equals the first run's, pixel for pixel. The renderer is
not asked anything, so the probe reads any pin the same way.

The candidates for a line: every upright, normal-width face that covers all of the line's
characters (fc-list) and is in a file holding a face of: the family the renderer's own fontconfig
query gets for the line's script (queries.py), one of the first families fc-match sorts for the
line's characters (with the language the renderer gives the line: ja for kana, ko for Hangul,
zh-CN for Han alone when no language is set), or the family we intend (lines.json). Each is
copied out to a file of its own (face_file), into a folder that the candidate's fontconfig lists
alone (fonts_conf). The app's own file for the line's script (--script-fonts; D232) is a candidate
too: the first run is given it as the launcher gives it, and no other run is.

It needs python3, node, fc-list, fc-match and libfontconfig, and a Wayland session the app can open a window in.
No Pillow: the pictures are read here.

    probe.py --bundle dist/fontProbe.mjs --out DIR [--cli kit-react.mjs] [--jobs 4]
             [--interface-fonts A.ttf:B.ttf] [--code-fonts C.ttf] [--script-fonts Hang=D.ttf]
             [--only he,ar]

--only draws those lines alone, so that their script's fallback is the first the app loads (with
the whole page, an emoji line loads the symbol families, DejaVu Sans among them, first). `forms` is
the line of Han characters, whose regional forms are named without any candidate.
--language gives the app a language (a BCP 47 tag) from its start.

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

import queries
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
PROBE = json.load(open(os.path.join(HERE, "lines.json"), encoding="utf-8"))
LINES, FORMS = PROBE["lines"], PROBE["forms"]
WEIGHTS = (400, 500, 600)
# The language the renderer shapes and falls back in for each line when the app sets none
# (rune-text fonts/language.rs: of_text).
LANG = {"ja": "ja", "zh-hans": "zh-CN", "zh-hant": "zh-CN", "ko": "ko"}
# The renderer's own fontconfig query for each line (queries.py): LANG:SCRIPT.
ASKS = {"ja": "ja:Hira", "zh-hans": "zh-CN:Hani", "zh-hant": "zh-CN:Hani", "ko": "ko:Hang",
        "ar": "Arab", "he": "Hebr", "th": "Thai", "hi": "Deva"}
# The lines whose script our apps may have a file of their own for (KIT_FONT_SCRIPTS): its tag.
OWN = {"ko": "Hang", "th": "Thai"}
# Characters no font is asked for (joiners, variation selectors): left out of the coverage query.
NO_FONT = {0x200D, 0xFE0E, 0xFE0F}
SIZE = "1000x440"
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
    """One start of the probe app, with `fontconfig` as its fontconfig file (None: the system's) and
    `scripts` as its files for one script each (KIT_FONT_SCRIPTS)."""

    def __init__(self, args, appdir, run_dir, name, fontconfig, scripts=""):
        os.makedirs(run_dir, exist_ok=True)
        self.sock = os.path.join(run_dir, f"{name}.sock")
        if os.path.exists(self.sock):
            os.remove(self.sock)
        env = dict(os.environ, KIT_INSPECT=self.sock, KIT_TITLE=f"font-probe {name}", KIT_FONT_SCRIPTS=scripts)
        if args.only:
            env["FONT_PROBE_ONLY"] = args.only
        if args.language:
            env["FONT_PROBE_LANGUAGE"] = args.language
        if args.interface_fonts:
            env["KIT_FONT_INTERFACE"] = args.interface_fonts
        if args.code_fonts:
            env["KIT_FONT_CODE"] = args.code_fonts
        if fontconfig is not None:
            env["FONTCONFIG_FILE"] = fontconfig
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


def han_forms(drawn):
    """Which languages' forms the Han line with nothing beside it is drawn in, and which it is not:
    the first three characters of each fp-forms line (the same three, at the same place) compared
    pixel for pixel with the line that has them alone. None when it was not drawn."""
    if "fp-forms-none" not in drawn:
        return None
    w, h, bpp, rows = drawn["fp-forms-none"]
    x0, x1 = w, -1
    for r in rows:
        xs = [x for x in range(w) if r[x * bpp:x * bpp + bpp] != rows[0][:bpp]]
        if xs:
            x0, x1 = min(x0, xs[0]), max(x1, xs[-1])
    def part(pic):
        return b"".join(r[x0 * bpp:(x1 + 1) * bpp] for r in pic[3])
    none = part(drawn["fp-forms-none"])
    same = [f["key"] for f in FORMS[1:] if f"fp-forms-{f['key']}" in drawn and part(drawn[f"fp-forms-{f['key']}"]) == none]
    other = [f["key"] for f in FORMS[1:] if f"fp-forms-{f['key']}" in drawn and f["key"] not in same]
    return same, other


def forms_said(forms, language):
    if forms is None:
        return "Han forms: not drawn\n"
    same, other = forms
    return (f"Han with {'the language ' + language if language else 'no language'} ({FORMS[0]['text']}): drawn in the forms of {', '.join(same) or 'none of ' + ', '.join(other)}"
            f"{'; unlike ' + ', '.join(other) if same and other else ''} (the same characters beside kana, bopomofo, Hangul)\n")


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
    """Each line's picture, as (width, height, bpp, rows): its own box, widened sideways for ink
    that overhangs it (nothing else is beside a line), not up or down (the next line is there)."""
    tree = app.call("tree")
    out = {}
    for id in ids:
        n = find(tree, id)
        if not n:
            continue
        x, y, w, h = n["bounds"]
        path = os.path.join(out_dir, f"{id}.png")
        app.call("snapshot", path=path, rect=[max(0, x - 6), y, w + 60, h])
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


def difference(a, b, bpp):
    """0 when the two inks are the same pixels. Otherwise the mean channel difference (0 to 1) at
    the best placement of one on the other, when their sizes are within a pixel: the same face put
    on another baseline (a line whose first font is the candidate, not Inter) lands a fraction of a
    pixel lower or higher, and is drawn a little differently. 1 when the sizes differ more."""
    (aw, ah, ap), (bw, bh, bp) = a, b
    if not ap or not bp or abs(aw - bw) > 1 or abs(ah - bh) > 1:
        return 1.0
    if a == b:
        return 0.0
    w, h = max(aw, bw) + 1, max(ah, bh) + 1

    def canvas(iw, ih, px, dx, dy):
        c = [bytearray(w * bpp) for _ in range(h)]
        for y in range(ih):
            c[y + dy][dx * bpp:(dx + iw) * bpp] = px[y * iw * bpp:(y + 1) * iw * bpp]
        return c

    base = canvas(aw, ah, ap, 0, 0)
    best = 1.0
    for dx in (0, 1):
        for dy in (0, 1):
            other = canvas(bw, bh, bp, dx, dy)
            d = sum(sum(abs(p - q) for p, q in zip(r, s)) for r, s in zip(base, other)) / (255 * w * h * bpp)
            best = min(best, d)
    # The other way round too: a shifted by one against b.
    other = canvas(bw, bh, bp, 0, 0)
    for dx in (0, 1):
        for dy in (0, 1):
            if dx or dy:
                shifted = canvas(aw, ah, ap, dx, dy)
                d = sum(sum(abs(p - q) for p, q in zip(r, s)) for r, s in zip(shifted, other)) / (255 * w * h * bpp)
                best = min(best, d)
    return max(best, 1e-6)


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


def own_faces(scripts):
    """The app's own files for one script each, by the script's tag, as faces."""
    out = {}
    for tag, file in (entry.split("=", 1) for entry in scripts.split(":") if entry):
        family = fc(["fc-scan", "--format", "%{family[0]}\n", file]).splitlines()[0]
        out[tag] = {"file": file, "index": 0, "family": family, "style": "variable", "weight": "variable",
                    "width": "", "slant": "", "spacing": ""}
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


def asked_family(said, line):
    asked = said[line["key"]]["renderer"]
    return asked["family"] + (" (some cut)" if asked["cut"] else "") if asked else "(symbols, emoji)"


def renderer_asks(line):
    """The family the renderer's own query gets for a line, and the faces of it that it keeps."""
    if line not in ASKS:
        return None
    lang, _, script = ASKS[line].rpartition(":")
    family = queries.fallback(script, lang or None)
    if not family:
        return None
    files = queries.family_files(family)
    return {"query": ASKS[line], "family": family,
            "kept": [f"{s} ({w})" for _, s, w, _ in files[:queries.FILES_KEPT]],
            "cut": [f"{s} ({w})" for _, s, w, _ in files[queries.FILES_KEPT:]]}


def key(face):
    # A variable font's named instances are listed as faces of their own (index + instance << 16):
    # one file, drawn at any weight, so one candidate.
    return face["file"], face["index"] & 0xFFFF


def upright(face):
    # fontconfig's scale: slant 0 roman, width 100 normal. A family made for code is left out
    # unless it is the one fontconfig or we name (the filter on families is the caller's).
    return face["slant"] in ("", "0") and face["width"] in ("", "100") and " Mono" not in face["family"]


def name_table(family, style):
    """A `name` table naming only this family and style (Windows, Unicode, English)."""
    names = [(1, family), (2, style), (4, f"{family} {style}"), (6, (family + "-" + style).replace(" ", "")),
             (16, family), (17, style)]
    strings, records = b"", b""
    for id, s in names:
        e = s.encode("utf-16-be")
        records += struct.pack(">HHHHHH", 3, 1, 0x409, id, len(e), len(strings))
        strings += e
    return struct.pack(">HHH", 0, len(names), 6 + 12 * len(names)) + records + strings


def face_file(face, dir):
    """This face alone, in a file of its own, under its own family name: copied out of a collection
    when it is in one (a CJK collection holds the faces of four regions, which fontconfig would
    choose among by language), and named Regular, so that two faces of one family cannot be told
    apart by name, only by their weight and pixels."""
    path, index = face["file"], face["index"] & 0xFFFF
    with open(path, "rb") as f:
        data = f.read()
    off = struct.unpack(">I", data[12 + 4 * index:16 + 4 * index])[0] if data[:4] == b"ttcf" else 0
    version, count = struct.unpack(">IH", data[off:off + 6])
    recs = [struct.unpack(">4sIII", data[off + 12 + 16 * i:off + 28 + 16 * i]) for i in range(count)]
    tables = {tag: data[o:o + n] for tag, _, o, n in recs}
    family = face["family"]
    tables[b"name"] = name_table(family, "Regular")
    p = 1
    while p * 2 <= len(tables):
        p *= 2
    head = struct.pack(">IHHHH", version, len(tables), p * 16, p.bit_length() - 1, len(tables) * 16 - p * 16)
    at = 12 + 16 * len(tables)
    table_dir, body = b"", b""
    for tag in sorted(tables):
        t = tables[tag]
        table_dir += struct.pack(">4sIII", tag, 0, at + len(body), len(t))
        body += t + b"\0" * (-len(t) % 4)
    out = os.path.join(dir, family.replace(" ", "-") + ".otf")
    with open(out, "wb") as f:
        f.write(head + table_dir + body)
    return out


def fonts_conf(dir):
    """A fontconfig file that lists `dir` and nothing else: no system font, and none of the
    system's rules, so that every fallback the renderer asks for gets the one face in `dir`."""
    path = os.path.join(dir, "fonts.conf")
    with open(path, "w") as f:
        f.write(f'<?xml version="1.0"?>\n<fontconfig>\n  <dir>{dir}</dir>\n  <cachedir>{dir}/cache</cachedir>\n</fontconfig>\n')
    return path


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
    ap.add_argument("--script-fonts", default=os.environ.get("KIT_FONT_SCRIPTS", ""))
    ap.add_argument("--only", default=None, help="these lines alone (keys, comma-separated): a script whose fallback is the first the app loads")
    ap.add_argument("--language", default=None, help="the app's language (a BCP 47 tag)")
    args = ap.parse_args()
    global LINES
    if args.only:
        LINES = [l for l in LINES if l["key"] in args.only.split(",")]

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
    own = own_faces(args.script_fonts)
    for l in LINES:
        pat, first, families = fontconfig_says(l["key"], l["text"])
        asked = renderer_asks(l["key"])
        said[l["key"]] = {"pattern": pat, "first": first, "sorted": families[:8], "renderer": asked}
        covering = [f for f in faces_covering(l["text"]) if upright(f)]
        wanted = set(families[:FAMILIES_SORTED]) | {l["intended"]} | ({asked["family"]} if asked else set())
        files = {f["file"] for f in covering if f["family"] in wanted}
        mine = [f for f in covering if f["file"] in files] + [own[t] for t in [OWN.get(l["key"])] if t in own]
        by_line[l["key"]] = mine
        for f in mine:
            k = key(f)
            if k in candidates and candidates[k]["index"] != f["index"]:
                candidates[k] = dict(candidates[k], style="variable", weight="variable")
            candidates.setdefault(k, f)

    print(f"font-probe: {len(candidates)} candidate faces for {len(LINES)} lines", flush=True)
    # Which run drew which face (runs/face-<n>/<line>.png).
    json.dump([dict(f, run=n) for n, f in enumerate(candidates.values())], open(os.path.join(out, "faces.json"), "w"), indent=1)

    # The app as it starts.
    first = App(args, appdir, runs, "as-started", None, args.script_fonts)
    try:
        first.ready()
        first.call("snapshot", path=os.path.join(out, "page.png"))
        extra = [] if args.only else [f"fp-mixed-{w}" for w in WEIGHTS]
        if not args.only or "forms" in args.only.split(","):
            extra += [f"fp-forms-{f['key']}" for f in FORMS]
        drawn = pictures(first, ids + extra, lines_dir)
    finally:
        first.stop()
    drawn_ink = {id: ink(p) for id, p in drawn.items()}

    # Each candidate face, the only one fontconfig has.
    def try_face(item):
        n, (k, face) = item
        lines = [l["key"] for l in LINES if any(key(f) == k for f in by_line[l["key"]])]
        mine = [f"fp-{k}-{w}" for k in lines for w in WEIGHTS]
        alone = os.path.join(faces_dir, str(n))
        os.makedirs(alone)
        face_file(face, alone)
        app = App(args, appdir, runs, f"face-{n}", fonts_conf(alone))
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
        return face, {id: difference(drawn_ink[id], ink(p), p[2]) for id, p in pics.items() if id in drawn_ink}

    scores = {id: [] for id in ids}
    with ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        for face, got in pool.map(try_face, enumerate(candidates.items())):
            for id, s in got.items():
                scores[id].append((s, face))

    # The report. A line is named when one face is the same pixels, or when the nearest face is
    # less than half as far as the next one (the same face on another baseline). Faces that tie
    # (the same glyphs in two families, as CJK families share many) are named together.
    rows, report, named = [], [], 0
    for l in LINES:
        for w in WEIGHTS:
            id = f"fp-{l['key']}-{w}"
            ranked = sorted(scores[id], key=lambda t: t[0])
            if not ranked:
                rows.append((l["name"], str(w), "no face here covers the line", "", "", asked_family(said, l), l["intended"], "no"))
                report.append({"line": l["key"], "weight": w, "drawn": None, "intended": l["intended"], "fontconfig": said[l["key"]]})
                continue
            best = ranked[0][0]
            ties = [f for s, f in ranked if s == best]
            rest = [s for s, f in ranked if s != best]
            sure = best == 0.0 or (best < 0.5 * rest[0] if rest else best < 0.05)
            named += sure
            how = "same pixels" if best == 0.0 else f"nearest, {best:.3f} against {rest[0]:.3f}" if rest else f"nearest, {best:.3f}"
            if not sure:
                how += " (unsure)"
            face = ties[0]
            families = sorted({f["family"] for f in ties})
            drawn_in = " = ".join(families) + f" {face['style']} ({face['weight']})"
            # fontconfig's weights: 80 regular, 100 medium, 180 semibold, 200 bold. A face of the
            # intended family is as intended when it is the nearest the family has to the weight
            # asked, which the probe does not know: it says how far it is instead.
            asked_fc = {400: 80, 500: 100, 600: 180}[w]
            got_fc = int(face["weight"]) if str(face["weight"]).isdigit() else asked_fc
            weights_of_family = {c["weight"] for c in candidates.values() if c["family"] == face["family"]}
            off = "" if got_fc == asked_fc or len(weights_of_family) < 2 else f", {'heavier' if got_fc > asked_fc else 'lighter'} than asked"
            is_intended = ("yes" if l["intended"] in families else "no") + off
            report.append({"line": l["key"], "weight": w, "drawn": ties, "how": how, "sure": sure,
                           "intended": l["intended"], "is_intended": is_intended, "fontconfig": said[l["key"]],
                           "closest": [[f["family"] + " " + f["style"], os.path.basename(f["file"]), f["index"], round(s, 4)]
                                       for s, f in ranked[:6]]})
            rows.append((l["name"], str(w), drawn_in, how,
                         os.path.basename(face["file"]) + (f"#{face['index']}" if face["index"] else ""),
                         asked_family(said, l), l["intended"], is_intended))
    forms = han_forms(drawn)
    head = ("line", "weight", "drawn in", "how sure", "file", "the renderer's query gets", "intended", "as intended")
    widths = [max(len(r[i]) for r in rows + [head]) for i in range(len(head))]
    text = "\n".join("  ".join(c.ljust(widths[i]) for i, c in enumerate(r)) for r in [head] + rows)
    fcv = fc(["fc-match", "--version"]).strip() or fc(["fc-list", "--version"]).strip()
    text += f"\n\n{named} of {len(rows)} lines named; {len(candidates)} faces tried; {fcv}\n"
    for l in LINES:
        s = said[l["key"]]
        r = s["renderer"]
        if r:
            text += f"the renderer asks fontconfig, {l['key']} ({r['query']}): {r['family']}; faces kept: {', '.join(r['kept'])}" + (f"; cut: {', '.join(r['cut'])}" if r["cut"] else "") + "\n"
        text += f"fc-match, {l['key']} ({s['pattern'][:60]}...): {s['first']}; sorted: {', '.join(s['sorted'][:6])}\n"
    text += forms_said(forms, args.language)
    open(os.path.join(out, "report.txt"), "w").write(text)
    json.dump({"rows": report, "forms": forms and dict(zip(("same", "other"), forms)), "faces_tried": len(candidates)}, open(os.path.join(out, "report.json"), "w"), indent=1)
    print(text, flush=True)
    return 0 if named == len(rows) else 1


if __name__ == "__main__":
    sys.exit(main())
