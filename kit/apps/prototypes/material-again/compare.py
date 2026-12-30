#!/usr/bin/env python3
"""T2753: the scene of match.canvas.tsx drawn by the real compositor at scale 2, for each wallpaper,
light and dark: a chosen picture (through a stand-in for the picture helper, painting the same field
as the canvas), layer surfaces for what is behind, and a window whose whole surface is the material
with its color told as an app tells it (`set_fill`). Writes PNGs and, for each, the tint the
compositor used.

    python3 -I compare.py --target DIR --out DIR      (a `checked` build with test-hooks)
"""
import argparse, importlib.util, json, os, re, socket, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.abspath(os.path.join(HERE, "..", "..", "..", ".."))
spec = importlib.util.spec_from_file_location("hc", os.path.join(REPO, "desktop", "compositor", "test", "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

SIZE, SCALE = (1000, 640), 2
BLOCKS = (((120, 90), (520, 380), "ffffff"), ((160, 300), (220, 140), "000000"), ((420, 130), (180, 140), "d0342c"))
FRONT = (380, 240, 500, 340)


def wallpapers():
    """The fields, read from the canvas's own file."""
    src = open(os.path.join(HERE, "..", "materials", "wallpaper-tint.ts")).read()
    src = src[src.index("export const WALLPAPERS"):src.index("export const WALLPAPER_IDS")]
    out = {}
    for name, body in re.findall(r"(\w+): \{ id: \"\w+\", rows: \[(.*?)\n  \] \},", src, re.S):
        out[name] = [re.findall(r'"(#\w{6})"', row) for row in re.findall(r"\[([^\[\]]*)\]", body)]
    assert len(out) == 6, list(out)
    return out


STAND_IN = """#!PYTHON -I
import json, os, sys
rows = json.loads(os.pread(0, 65536, 0))["rows"]
w, h = map(int, sys.argv[sys.argv.index("--fill") + 1].split("x"))
c = [[[int(x[i:i + 2], 16) for i in (1, 3, 5)] for x in row] for row in rows]
nr, nc = len(c) - 1, len(c[0]) - 1
out = bytearray()
for y in range(h):
    v = (y + 0.5) / h
    ry = min(nr - 1, int(v * nr)); ty = v * nr - ry
    for x in range(w):
        u = (x + 0.5) / w
        cx = min(nc - 1, int(u * nc)); tx = u * nc - cx
        px = []
        for k in (0, 1, 2):
            top = c[ry][cx][k] + (c[ry][cx + 1][k] - c[ry][cx][k]) * tx
            bot = c[ry + 1][cx][k] + (c[ry + 1][cx + 1][k] - c[ry + 1][cx][k]) * tx
            px.append(int(top + (bot - top) * ty + 0.5))
        out += bytes((px[0], px[1], px[2], 255))
says = {"protocol": 1, "kind": "png", "width": w, "height": h, "color": "srgb"}
sys.stdout.buffer.write(json.dumps(says).encode() + b"\\n" + bytes(out))
"""


def run(name, rows, target, work, out):
    rt = os.path.join(work, name)
    folder = os.path.join(rt, "settings")
    os.makedirs(os.path.join(folder, "wallpapers"), 0o700)
    os.chmod(rt, 0o700)
    helper = os.path.join(rt, "picture-helper")
    with open(helper, "w") as f:
        f.write(STAND_IN.replace("PYTHON", os.path.realpath(sys.executable)))
    os.chmod(helper, 0o700)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}
    if rows:
        with open(os.path.join(folder, "wallpapers", "00000000000018a5"), "w") as f:
            json.dump({"rows": rows}, f)
        with open(os.path.join(folder, "wallpaper.json"), "w") as f:
            json.dump({"picture": "00000000000018a5"}, f)
        env.update({"ROUGE_SHORTCUT_KEY_FOLDER": folder, "ROUGE_COMPOSITOR_TEST_PICTURE_HELPER": helper})
    sock = os.path.join(rt, "probe.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(2)
    pc = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    hc.SIZE = (SIZE[0] * SCALE, SIZE[1] * SCALE)
    comp, ctl, cenv, log = hc.start("gles", target, rt, "w-" + name, env,
                                    ("--no-shell-folders", "--scale", str(SCALE), "--shell", f"{pc} --connect {sock}"), plain=False, corners=False)
    probes = []
    do = lambda cmd, **more: hc.told_to(ctl, {"cmd": cmd, **more})
    try:
        bg = hc.ShellProbe(listener)
        do("set_alignment", hold=0)
        for i, ((x, y), (w, h), color) in enumerate(BLOCKS):
            bg(f"layer b{i} bottom {w} {h} {color} anchor=tl margin={y},0,0,{x}")
        if rows:
            assert hc.wait_for(lambda: do("wallpaper")["wallpaper"]["shows"] == "picture", 30), do("wallpaper")
        for look, fill in (("light", "f2f2f2d6"), ("dark", "1b1b1bd9")):
            p = hc.Probe(target, cenv)
            probes.append(p)
            before = {w["id"] for w in do("windows")["windows"]}
            p("material version 2")
            p(f"toplevel {FRONT[2]} {FRONT[3]} 03000000")
            wid = hc.wait_for(lambda: next((w["id"] for w in do("windows")["windows"] if w["id"] not in before), None), 5)
            for c in ("shape radius 18", f"shape drag 0 0 {FRONT[2]} 40", "shape commit"):
                p(c)
            at = lambda: next(w for w in do("windows")["windows"] if w["id"] == wid)
            w = at()
            do("test_drag", x=w["x"] + 60, y=w["y"] + 15, to_x=FRONT[0] + 60, to_y=FRONT[1] + 15)
            hc.wait_for(lambda: (at()["x"], at()["y"]) == FRONT[:2], 5)
            for c in (f"material win rects 0 0 {FRONT[2]} {FRONT[3]} 0", f"material win fill {fill}", "material win commit"):
                p(c)
            do("test_motion", x=2, y=SIZE[1] - 2)
            time.sleep(0.8)
            png = hc.ask(ctl, {"cmd": "picture"}, timeout=60)["png"]
            with open(os.path.join(out, f"{name}-{look}.png"), "wb") as f:
                f.write(png)
            material = do("material")
            print("SAW " + json.dumps({"wallpaper": name, "look": look, "tint": material.get("tint"), "at": [at()["x"], at()["y"]],
                                       "admitted": material["stats"]["admitted"], "fills": material.get("fill")}), flush=True)
            p.close()
            probes.remove(p)
            hc.wait_for(lambda: wid not in {w["id"] for w in do("windows")["windows"]}, 5)
    finally:
        for p in probes:
            p.close()
        listener.close()
        hc.stop(comp, log)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", required=True)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    work = tempfile.mkdtemp(prefix="t2753-", dir="/tmp")
    for name, rows in (*wallpapers().items(), ("default", None)):
        try:
            run(name, rows, a.target, work, a.out)
        except Exception as e:
            print(f"FAILED {name}: {e!r}", flush=True)


if __name__ == "__main__":
    main()
