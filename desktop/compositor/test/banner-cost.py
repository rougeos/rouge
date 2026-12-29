#!/usr/bin/env python3
"""What a frame costs where the computer draws, with three banners over a film: the banners as they
are, and with the blur behind them (T2491). A trial, not for main.

    python3 -I test/banner-cost.py [--renderer pixman]
"""
import argparse
import importlib.util
import os
import socket
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("frame_cost_tool", os.path.join(HERE, "frame-cost.py"))
fc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(fc)
hc = fc.hc

# Three cards of 360x92, 8 between, in their surface with room for the shadow, as the banners have.
W, H, CARD = 384, 316, (360, 92)
CARDS = [(16, 8 + k * (CARD[1] + 8), *CARD, 16) for k in range(3)]
SECONDS = 4.0


def one(target, work, renderer, size, scale, film, what, nth):
    rt = os.path.join(work, str(nth))
    os.mkdir(rt, 0o700)
    hc.SIZE = size
    folder, path = os.path.join(rt, "shell.d"), os.path.join(rt, "shell.sock")
    os.mkdir(folder, 0o700)
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {path}\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-cost", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"},
                                    ("--scale", str(scale), "--shell-folders", folder), plain=False)
    scene = fc.Scene(target, cenv, ctl)
    pw, ph = int(size[0] / scale), int(size[1] / scale)
    try:
        shell = hc.ShellProbe(listener)
        shell("material version 3")
        layer = f"layer banners overlay {W} {H} d6ffffff anchor=tr margin=28,0,0,0 keyboard=none"
        answer = shell(layer)
        if not answer.startswith("configured"):
            raise RuntimeError(answer)
        rects = {"none": [], "cards": CARDS, "area": [(0, 0, W, H, 0)], "follows": [(0, 0, 65536, 65536, 0)], "fades": [(0, 0, 65536, 65536, 0)], "next": [(0, 0, 65536, 65536, 0)]}[what]
        if rects:
            shell("material layer:banners rects " + " ".join(str(n) for r in rects for n in r))
            if what in ("follows", "fades", "next"):
                shell("material layer:banners tint 214")
            shell("material layer:banners commit")
        p, _ = scene.window(pw, ph, "01503070", "fullscreen")
        if film == "whole":
            fc.animate(p, f"{pw}x{ph}")
        elif film == "window":
            fc.animate(p, "960x540", (pw - 960 if pw > 960 else 0, 40))
        time.sleep(1.0)
        if what == "next":  # (The first have gone, and the ones after them are measured.)
            for line in ("material layer:banners destroy", "layer-destroy banners", layer, "material layer:banners rects 0 0 65536 65536 0",
                         "material layer:banners tint 214", "material layer:banners commit"):
                answer = shell(line)
                if answer != "ok" and not answer.startswith("configured"):
                    raise RuntimeError(f"{line}: {answer}")
            time.sleep(1.0)
        fading = None
        if what == "fades":  # (Painted anew in every other of its frames.)
            fading = threading.Thread(target=lambda: shell(f"layer-frames banners {int(SECONDS * 1000) + 800} {W} {H} 6bffffff"))
            fading.start()
            time.sleep(0.3)
        steps = {}
        r = hc.ask(ctl, {"cmd": "frame_cost", "mode": "times", "age": 1})
        before, t = hc.ask(ctl, {"cmd": "material"}), time.monotonic()
        cpu = lambda: sum(int(v) for v in open(f"/proc/{comp.pid}/stat").read().rsplit(")", 1)[1].split()[11:13]) / os.sysconf("SC_CLK_TCK")
        c0 = cpu()
        time.sleep(SECONDS)
        took, used = time.monotonic() - t, cpu() - c0
        after = hc.ask(ctl, {"cmd": "material"})
        cost = hc.ask(ctl, {"cmd": "frame_cost"}, timeout=30)["cost"]
        hc.ask(ctl, {"cmd": "frame_cost", "mode": "off"})
        steps = cost["steps"]
        if fading:
            fading.join()
        n = steps.get("compose", {}).get("n", 0)
        say = lambda k: f"{steps[k]['p50_us'] / 1000:.1f} (most {steps[k]['max_us'] / 1000:.1f})" if k in steps else "-"
        st = after["stats"]
        print(f"ROW {renderer} {size[0]}x{size[1]} at {scale}, film {film}, blur {what}: {n / took:.0f} frames a second; ms a frame: "
              f"compose {say('compose')}, draw {say('render (damage and drawing)')}; blurs {st['blurs'] - before['stats']['blurs']}, "
              f"the last {st['last_blur_ms']:.1f} ms, drawn {after['drawn']}; processor {100 * used / took:.0f}% of one", flush=True)
        if nth == 0:
            print("steps:", {k: round(v["p50_us"]) for k, v in steps.items()}, flush=True)
    finally:
        scene.close()
        hc.stop(comp, log)
        listener.close()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--renderer", default="pixman")
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked")
    a = ap.parse_args()
    n = 0
    with tempfile.TemporaryDirectory(prefix="rouge-banner-cost-") as work:
        for size, scale in (((1920, 1080), 1), ((2560, 1600), 2), ((3840, 2160), 2)):
            for film in ("whole", "whole"):
                for what in ("none", "follows", "next"):
                    one(a.target, work, a.renderer, size, scale, film, what, n)
                    n += 1
    print(f"DONE: {n} scenes read", flush=True)


if __name__ == "__main__":
    main()
