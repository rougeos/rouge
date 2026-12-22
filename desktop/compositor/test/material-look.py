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
    a = ap.parse_args()
    os.makedirs(a.out, exist_ok=True)
    work = tempfile.mkdtemp(prefix="material-look-")
    try:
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
