#!/usr/bin/env python3
"""Pictures and timings of the material's blur behind a surface (T530).

For each renderer and scale asked, a headless compositor with the test
painter (the windows' shadows as the design states them, T155), a busy
background layer, an opaque busy
window, and a window whose whole surface is the material (rouge_material_v1)
with the design's tint over it, light then dark. It writes, from the
compositor's own picture (never a screen):

  - <renderer>-s<scale>-light.png, -dark.png: the material window partly over
    the background and partly over the other window;
  - <renderer>-s<scale>-off.png: the same with the material off (the bare
    tint over what is behind, what a client must not show);
  - <renderer>-s1-drag-<k>.png: a drag of the light window, frame by frame,
    and (pixman) -frozen-<k>.png back with the material frozen while it moves;

and prints the timings: full frames (bench) with the blur kept and with it
made again each frame, the frames drawn while the window is dragged, and the
memory the blur holds (the control socket's `material`), and the choice
pixman's rule made for a move (`auto_choice`).

Usage (from desktop/compositor, after `cargo build --profile checked --bins --examples`):

    python3 -I test/material-look.py --out DIR [--renderer gles,pixman] [--scale 1,2,1.5] [--print]
    python3 -I test/material-look.py --out DIR --match SNAPSHOTS [--renderer gles,pixman]

--match: the comparison with the material drawn in a window (the canvas
entry "Material: the compositor's match", kit/apps/prototypes/materials/
compositorMatch.canvas.tsx, its snapshot at scale 1 in SNAPSHOTS): flat
blocks under a window whose whole surface is the material, light and dark,
at scale 1; the mean and worst channel difference over the window inset by
30 points, and the same over the band between that inset and the edge
(shown, not judged); and the pictures side by side.

--print: each PNG also printed as one base64 line ("PNG name data"), for a
run whose files cannot be fetched.
"""
import argparse
import base64
import importlib.util
import json
import os
import shutil
import socket
import struct
import tempfile
import time
import zlib

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("headless_check", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hc)

SIZE = (1280, 800)
# The design (D226): the tint over the blur; the window radius (window-context.ts).
LIGHT, DARK = "ccffffff", "c21e1e1e"
RADIUS = 18
OTHER = (80, 140, 520, 360)
MAT = (380, 240, 560, 380)


def png(w, h, rows):
    """RGBA8 rows (a flat bytes object) as a PNG."""
    raw = b"".join(b"\x00" + rows[y * w * 4:(y + 1) * w * 4] for y in range(h))

    def chunk(kind, data):
        c = struct.pack(">I", len(data)) + kind + data
        return c + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def crop(rows, x0, y0, w, h):
    """A box of the decoded picture's rows (bytes a row), as flat RGBA8."""
    return b"".join(bytes(rows[y0 + y][x0 * 4:(x0 + w) * 4]) for y in range(h))


def picture(ctl):
    data = hc.ask(ctl, {"cmd": "picture"}, timeout=60)["png"]
    w, h, rows = hc.png_rgba(data)
    return w, h, rows


def save(out, name, ctl, scale, box, also_print):
    """The picture of `box` (points), at the output's pixels."""
    w, h, rows = picture(ctl)
    x0, y0, bw, bh = (round(v * scale) for v in box)
    bw, bh = min(bw, w - x0), min(bh, h - y0)
    data = png(bw, bh, crop(rows, x0, y0, bw, bh))
    with open(os.path.join(out, name), "wb") as f:
        f.write(data)
    if also_print:
        print("PNG " + name + " " + base64.b64encode(data).decode(), flush=True)
    print(f"  wrote {name} ({bw}x{bh}, {len(data) // 1024} KB)", flush=True)


def read_png(path):
    """An 8-bit RGB or RGBA PNG (the canvas's snapshots are either): its
    width, height and rows of RGBA bytes."""
    d = open(path, "rb").read()
    pos, idat, w, h, kind = 8, b"", 0, 0, 6
    while pos < len(d):
        n, k = struct.unpack(">I4s", d[pos:pos + 8])
        c = d[pos + 8:pos + 8 + n]
        if k == b"IHDR":
            w, h = struct.unpack(">II", c[:8])
            assert c[8] == 8 and c[9] in (2, 6) and c[12] == 0, f"{path}: only 8-bit RGB or RGBA, not interlaced"
            kind = c[9]
        elif k == b"IDAT":
            idat += c
        pos += 12 + n
    raw, bpp = zlib.decompress(idat), 4 if kind == 6 else 3
    st, rows, prev, i = w * bpp, [], bytearray(w * bpp), 0
    for _ in range(h):
        f, line = raw[i], bytearray(raw[i + 1:i + 1 + st])
        i += 1 + st
        for x in range(st):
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
                pp = a + b - c
                pa, pb, pc = abs(pp - a), abs(pp - b), abs(pp - c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        prev = line
        rows.append(line if bpp == 4 else bytearray(b"".join(bytes(line[k:k + 3]) + b"\xff" for k in range(0, st, 3))))
    return w, h, rows


def match(renderer, target, work, out, snaps):
    """The compositor's material against the framework's own, at scale 1."""
    # The canvas's picture and its panel's box (the snapshot's tree).
    tree_file = next(os.path.join(snaps, f) for f in sorted(os.listdir(snaps))
                     if f.endswith(".tree.json") and "match-panel" in open(os.path.join(snaps, f)).read())
    tree = json.load(open(tree_file))
    ox, oy = tree["bounds"][:2]

    def find(n):
        if n.get("id") == "match-panel":
            return n
        return next((m for c in n.get("children", []) for m in [find(c)] if m), None)
    px, py, pw, ph = find(tree)["bounds"]
    panel = (round(px - ox), round(py - oy), round(pw), round(ph))
    slug = tree_file[:-len(".tree.json")]
    name = f"{renderer}-match"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(2)
    pc = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    hc.SIZE = SIZE
    shells = ["--shell", f"{pc} --connect {sock}", "--shell", f"{tp} --set s --design-shadow"]
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, ("--no-shell-folders", *shells))
    probes = []

    def ids():
        return {w["id"]: w for w in hc.ask(ctl, {"cmd": "windows"})["windows"]}

    try:
        bg = hc.ShellProbe(listener)
        print("  layer: " + bg("layer wall background 0 0 02000000 anchor=tblr"), flush=True)
        for look, tint in (("light", LIGHT), ("dark", DARK)):
            p = hc.Probe(target, cenv)
            probes.append(p)
            before = set(ids())
            p(f"toplevel {panel[2]} {panel[3]} {tint}")
            wid = hc.wait_for(lambda: next((i for i in ids() if i not in before), None), 5)
            for c in (f"shape radius {RADIUS}", f"shape drag 0 0 {panel[2]} 40", "shape commit"):
                p(c)
            w = ids()[wid]
            hc.ask(ctl, {"cmd": "test_drag", "x": w["x"] + 60, "y": w["y"] + 15, "to_x": panel[0] + 60, "to_y": panel[1] + 15})
            hc.wait_for(lambda: (ids()[wid]["x"], ids()[wid]["y"]) == panel[:2], 5)
            p(f"material win rects 0 0 {panel[2]} {panel[3]} 0")
            p("material win commit")
            # The pointer out of the compared parts.
            hc.ask(ctl, {"cmd": "test_motion", "x": SIZE[0] - 5, "y": SIZE[1] - 5})
            time.sleep(0.4)
            cw, ch, crows = picture(ctl)
            kw, kh, krows = read_png(os.path.join(snaps, f"{slug}.{look}.png"))
            inset, band = [], []
            x0, y0, x1, y1 = panel[0], panel[1], panel[0] + panel[2], panel[1] + panel[3]
            for y in range(y0, y1):
                for x in range(x0, x1):
                    d = max(abs(crows[y][x * 4 + k] - krows[y][x * 4 + k]) for k in range(3))
                    inner = x0 + 30 <= x < x1 - 30 and y0 + 30 <= y < y1 - 30
                    # The band: the window's edge to the inset, less the corners' squares.
                    corner = (x < x0 + RADIUS or x >= x1 - RADIUS) and (y < y0 + RADIUS or y >= y1 - RADIUS)
                    (inset if inner else band if not corner else []).append(d)
            # The blocks outside, where neither draws anything over them: the two pictures line up.
            far = [max(abs(crows[y][x * 4 + k] - krows[y][x * 4 + k]) for k in range(3)) for y in range(10, 60, 7) for x in range(10, 300, 13)]

            def summary(ds):
                ds = sorted(ds)
                return {"mean": round(sum(ds) / len(ds), 2), "p99": ds[int(len(ds) * 0.99)], "worst": ds[-1], "n": len(ds)}
            print("MATCH " + json.dumps({"renderer": renderer, "look": look, "inset30": summary(inset), "band": summary(band),
                                         "outside": summary(far), "canvas": [kw, kh], "compositor": [cw, ch]}), flush=True)
            bw, bh = panel[2] + 120, panel[3] + 120
            bx, by = panel[0] - 60, panel[1] - 60
            side = b"".join(bytes(crows[by + y][bx * 4:(bx + bw) * 4]) + bytes(krows[by + y][bx * 4:(bx + bw) * 4]) for y in range(bh))
            with open(os.path.join(out, f"{name}-{look}.png"), "wb") as f:
                f.write(png(2 * bw, bh, side))
            p.close()
            probes.remove(p)
            hc.wait_for(lambda: wid not in ids(), 5)
    finally:
        for p in probes:
            p.close()
        listener.close()
        hc.stop(comp, log)


def stats(ms):
    s = sorted(ms)
    return {"n": len(s), "median": round(s[len(s) // 2], 2), "p95": round(s[int(len(s) * 0.95) - 1], 2), "max": round(s[-1], 2)}


def scene(renderer, scale, target, work, out, also_print):
    name = f"{renderer}-s{scale}"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    # The background is a layer surface: a probe started as a shell
    # process (only those may make one). No painter: the windows' shadows
    # are the ones made in code (frames.rs).
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(2)
    pc = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    # The mode in pixels: the same scene in points at every scale.
    hc.SIZE = (round(SIZE[0] * scale), round(SIZE[1] * scale))
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    # The test painter for the windows' shadows as the design states them
    # (T155: straight down), so the pictures read as the product's; on
    # pixman it gives the corner masks too.
    tp = os.path.abspath(os.path.join(target, "examples", "test-painter"))
    shells = ["--shell", f"{pc} --connect {sock}", "--shell", f"{tp} --set s --design-shadow"]
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, env, ("--no-shell-folders", "--scale", str(scale), *shells))
    probes = []
    report = {"renderer": renderer, "scale": scale}

    def probe():
        p = hc.Probe(target, cenv)
        probes.append(p)
        return p

    def ids():
        return {w["id"]: w for w in hc.ask(ctl, {"cmd": "windows"})["windows"]}

    def place(p, cmd, at, drag_bar=True):
        before = set(ids())
        p(cmd)
        new = next(i for i in ids() if i not in before)
        if drag_bar:
            p(f"shape radius {RADIUS}")
            p(f"shape drag 0 0 {at[2]} 40")
            p("shape commit")
        w = ids()[new]
        hc.ask(ctl, {"cmd": "test_drag", "x": w["x"] + 60, "y": w["y"] + 15, "to_x": at[0] + 60, "to_y": at[1] + 15})
        hc.wait_for(lambda: (ids()[new]["x"], ids()[new]["y"]) == (at[0], at[1]), 5)
        return new

    try:
        bg = hc.ShellProbe(listener)
        print("  layer: " + bg("layer wall background 0 0 01336699 anchor=tblr"), flush=True)
        other = probe()
        place(other, f"toplevel {OTHER[2]} {OTHER[3]} 01aa5533", OTHER)
        view = (40, 80, 960, 600)
        for look, tint in (("light", LIGHT), ("dark", DARK)):
            mat = probe()
            wid = place(mat, f"toplevel {MAT[2]} {MAT[3]} {tint}", MAT)
            print("  state: " + mat("material state") + "; set: " + mat(f"material win rects 0 0 {MAT[2]} {MAT[3]} 0") + " " + mat("material win commit"), flush=True)
            # The pointer out of the pictures.
            hc.ask(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
            time.sleep(0.3)
            save(out, f"{name}-{look}.png", ctl, scale, view, also_print)
            if look == "light":
                hc.ask(ctl, {"cmd": "set_material", "on": False})
                time.sleep(0.3)
                save(out, f"{name}-off.png", ctl, scale, view, also_print)
                hc.ask(ctl, {"cmd": "set_material", "on": True})
                time.sleep(0.3)
                # Full frames: the blur kept, then made again each frame.
                hc.ask(ctl, {"cmd": "bench", "frames": 5}, timeout=120)
                kept = hc.ask(ctl, {"cmd": "bench", "frames": 40}, timeout=300)["ms"]
                again = hc.ask(ctl, {"cmd": "bench", "frames": 40, "reblur": True}, timeout=300)["ms"]
                hc.ask(ctl, {"cmd": "set_material", "on": False})
                time.sleep(0.2)
                none = hc.ask(ctl, {"cmd": "bench", "frames": 40}, timeout=300)["ms"]
                hc.ask(ctl, {"cmd": "set_material", "on": True})
                time.sleep(0.2)
                report["bench_off"] = stats(none)
                report["bench_kept"] = stats(kept)
                report["bench_reblur"] = stats(again)
                report["material"] = hc.ask(ctl, {"cmd": "material"})
                # A drag over the other window and the background, its
                # frames as drawn (their time to draw), pictures at scale 1;
                # then back, with the material frozen while it moves.
                def drag(tag, step):
                    w = ids()[wid]
                    x, y = w["x"] + 60, w["y"] + 15
                    before = hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                    start_frames, start_blurs = before, hc.ask(ctl, {"cmd": "material"})["stats"]["blurs"]
                    timed_out = 0
                    hc.ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
                    for k in range(24):
                        x, y = x + step[0], y + step[1]
                        hc.ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
                        if not hc.wait_for(lambda: hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"] > before, 2):
                            timed_out += 1
                        before = hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                        if scale == 1 and k % 4 == 3 and tag != "auto":
                            save(out, f"{name}-{tag}-{k // 4}.png", ctl, scale, view, also_print)
                            before = hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                    recent = hc.ask(ctl, {"cmd": "frames"})["frames"]["recent"]
                    end_frames = hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                    w2 = ids()[wid]
                    report[f"{tag}_counts"] = {"frames": end_frames - start_frames, "no_frame": timed_out,
                                               "blurs": hc.ask(ctl, {"cmd": "material"})["stats"]["blurs"] - start_blurs,
                                               "moved": [w2["x"] - w["x"], w2["y"] - w["y"]], "recent": len(recent)}
                    hc.ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release"})
                    report[f"{tag}_frames_ms"] = stats([us / 1000.0 for _, us in recent[-24:]])

                # Live, then (pixman: OpenGL ES is always live) back frozen,
                # then the rule's own choice (blur.rs, FREEZE_OVER_MS).
                hc.ask(ctl, {"cmd": "set_material", "on": True, "freeze": "off"})
                drag("drag", (-12, 4))
                report["material_after_drag"] = hc.ask(ctl, {"cmd": "material"})
                if renderer == "pixman":
                    hc.ask(ctl, {"cmd": "set_material", "on": True, "freeze": "on"})
                    drag("frozen", (12, -4))
                    time.sleep(0.4)
                    if scale == 1:
                        save(out, f"{name}-frozen-after.png", ctl, scale, view, also_print)
                    hc.ask(ctl, {"cmd": "set_material", "on": True, "freeze": "auto"})
                    st = hc.ask(ctl, {"cmd": "material"})["stats"]
                    drag("auto", (-12, 4))
                    st2 = hc.ask(ctl, {"cmd": "material"})["stats"]
                    report["auto_choice"] = "frozen" if st2["moves_frozen"] > st["moves_frozen"] else "live"
                report["material_after_frozen"] = hc.ask(ctl, {"cmd": "material"})
                # Idle: nothing drawn, nothing blurred.
                blurs = report["material_after_frozen"]["stats"]["blurs"]
                f0 = hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                time.sleep(1.0)
                report["idle_1s"] = {"frames": hc.ask(ctl, {"cmd": "frames"})["frames"]["drawn"] - f0,
                                     "blurs": hc.ask(ctl, {"cmd": "material"})["stats"]["blurs"] - blurs}
            mat.close()
            probes.remove(mat)
            hc.wait_for(lambda: wid not in ids(), 5)
        print("REPORT " + json.dumps(report), flush=True)
    finally:
        for p in probes:
            p.close()
        listener.close()
        hc.stop(comp, log)
        for line in open(os.path.join(rt, name + ".log"), errors="replace"):
            if "material" in line or "panick" in line or "ERROR" in line:
                print("  log: " + line.rstrip(), flush=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--renderer", default="gles,pixman")
    ap.add_argument("--scale", default="1,2")
    ap.add_argument("--target", default=os.path.join("target", "checked"))
    ap.add_argument("--print", action="store_true")
    ap.add_argument("--match", help="the canvas's snapshots of the match entry, at scale 1")
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    work = tempfile.mkdtemp(prefix="material-look-")
    try:
        if a.match:
            for r in a.renderer.split(","):
                match(r, a.target, work, a.out, a.match)
            return
        for r in a.renderer.split(","):
            for s in a.scale.split(","):
                print(f"{r} at scale {s}", flush=True)
                try:
                    scene(r, float(s) if "." in s else int(s), a.target, work, a.out, a.print)
                except Exception as e:  # one scene's failure does not hide the others'
                    print(f"  FAILED: {e!r}", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
