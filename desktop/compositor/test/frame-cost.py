#!/usr/bin/env python3
"""What a frame is made of, without blur, in six scenes (T1567; docs/proposals/frame-cost.md).

Each scene is made with probe windows, which move by themselves, and read through the control
socket's `frame_cost`: first the pixels, then our own time by steps, never both at once.

    python3 -I test/frame-cost.py [--only SCENE,...] [--json FILE]
        on a headless compositor of its own, at 2560x1600 and 5120x2880 at 2 (the last scene also
        at 1.5, both ways), with a bar and a dock. After `cargo build --profile checked --bins
        --examples`. The times of a runner with no graphics card say nothing of a card.

    python3 -I test/frame-cost.py --read SECONDS [--only SCENE,...] [--json FILE]
        against the running session ($XDG_RUNTIME_DIR, $WAYLAND_DISPLAY), whose compositor has
        its control socket on: each scene's windows are opened in it, read for SECONDS and
        closed; `frame_cost` is off again after. Nothing else is changed. A running session takes
        no test input: the window of the scene `drag` is to be dragged by hand or by a script of
        the caller's while it is read.
"""
import argparse
import importlib.util
import json
import os
import socket
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("headless_check", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hc)

CTRL, LOGO = 29, 125
RADIUS = 18
SCENES = ("rest", "drag", "scroll", "video", "full-window", "full-video")
# Forever, as far as a reading goes.
FRAMES = 1_000_000


class Scene:
    """The probe windows of one scene, and what was asked of them."""

    def __init__(self, target, cenv, ctl):
        self.target, self.cenv, self.ctl = target, cenv, ctl
        self.probes = []

    def probe(self):
        self.probes.append(hc.Probe(self.target, self.cenv))
        return self.probes[-1]

    def window(self, w, h, color, flags=""):
        """A window with rounded corners, as our apps have them; its probe and its listing."""
        before = {x["id"] for x in hc.ask(self.ctl, {"cmd": "windows"})["windows"]}
        p = self.probe()
        answer = p(f"toplevel {w} {h} {color} {flags}".strip())
        if "fullscreen" not in flags:
            p(f"shape radius {RADIUS}")
            p("shape commit")
        new = hc.wait_for(lambda: [x for x in hc.ask(self.ctl, {"cmd": "windows"})["windows"] if x["id"] not in before and x["mapped"]] or None)
        if new is None:
            raise RuntimeError(f"no window: {answer!r}")
        return p, new[0]

    def close(self):
        for p in self.probes:
            # A probe that animates reads no more: ended, not asked.
            p.p.kill()
            p.close()


def animate(probe, side, at=(0, 0)):
    """The window drawn again at each of its frame callbacks: a square of `side` pixels of its
    buffer changed, its corner `at`."""
    probe.p.stdin.write(f"damages 1 {side} 32 {FRAMES} {at[0]} {at[1]}\n")
    probe.p.stdin.flush()


def make(scene, name, points):
    """The scene's windows on an output of `points`; returns the window that a drag takes."""
    pw, ph = points
    large = (pw * 3 // 4, ph * 3 // 4)
    if name == "rest":
        scene.window(pw // 2, ph // 2, "2e5a88")
        p, _ = scene.window(*large, "f2f2f2")
        animate(p, 16, (large[0] // 3, large[1] // 3))
    elif name == "drag":
        scene.window(*large, "2e5a88")
        scene.window(pw // 2, ph // 2, "88502e")
        return scene.window(pw // 2, ph // 2, "f2f2f2")[1]
    elif name == "scroll":
        scene.window(pw // 2, ph // 2, "2e5a88")
        p, _ = scene.window(*large, "f2f2f2")
        animate(p, 8192)
    elif name == "video":
        video, _ = scene.window(min(960, pw * 2 // 3), min(540, ph * 2 // 3), "101010")
        scene.window(pw // 4, ph // 4, "f2f2f2")
        animate(video, 8192)
    else:
        scene.window(pw // 2, ph // 2, "2e5a88")
        p, _ = scene.window(pw, ph, "101010", "fullscreen")
        if name == "full-video":
            animate(p, 8192)
        else:
            animate(p, 16, (pw // 3, ph // 3))
    return None


def drag(ctl, window, seconds):
    """The window moved back and forth, a step a refresh (headless, with test input)."""
    x, y = window["x"] + window["width"] // 2, window["y"] + window["height"] // 2
    for code in (CTRL, LOGO):
        hc.ask(ctl, {"cmd": "test_key", "code": code, "state": "press"})
    r = hc.ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "press"})
    if not r.get("ok"):
        raise RuntimeError(f"the press was refused: {r}")
    end, i = time.monotonic() + seconds, 0
    while time.monotonic() < end:
        i += 1
        at = (i * 8) % 320
        r = hc.ask(ctl, {"cmd": "test_motion", "x": x + min(at, 320 - at), "y": y})
        if not r.get("ok"):
            raise RuntimeError(f"the motion was refused: {r}")
        time.sleep(1 / 60)
    hc.ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release"})
    for code in (LOGO, CTRL):
        hc.ask(ctl, {"cmd": "test_key", "code": code, "state": "release"})


def read(ctl, window, seconds, headless):
    """The pixels, then the times, over `seconds` in all."""
    out = {}
    try:
        for mode in ("pixels", "times"):
            r = hc.ask(ctl, {"cmd": "frame_cost", "mode": mode, "age": 2})
            if not r.get("ok"):
                raise RuntimeError(f"frame_cost: {r}")
            if window and headless:
                drag(ctl, window, seconds / 2)
            else:
                time.sleep(seconds / 2)
            r = hc.ask(ctl, {"cmd": "frame_cost"}, timeout=30)
            out[mode] = r["cost"]
            out["screen"] = r["screen"]
    finally:
        hc.ask(ctl, {"cmd": "frame_cost", "mode": "off"})
    return out


def show(title, got):
    print(f"=== {title}", flush=True)
    for name, p in got["pixels"]["passes"].items():
        n = max(p["frames"], 1)
        mp = lambda v: f"{v / n / 1e6:.3f}"
        s = p["sum"]
        print(f"  pass {name}: {p['frames']} frames; a frame, in millions of pixels: changed {mp(s['changed'])}, written {mp(s['written'])}, "
              f"twice {mp(s['written'] - s['once'])}, cleared {mp(s['cleared'])}, read {mp(s['read'])}, blended {mp(s['blended'])}, at corners {mp(s['corners'])}")
        for kind, k in sorted(p["by_kind"].items(), key=lambda kv: -kv[1]["written"]):
            print(f"    {kind:24} written {mp(k['written'])}, covered {mp(k['covered'])}")
        under = ", ".join(f"{k} {mp(v)}" for k, v in sorted(p["under"].items(), key=lambda kv: -kv[1]) if v)
        print(f"    written under what does not say it is opaque: {under or 'nothing'}")
        print("    the last frame, front to back:")
        for e in p["last"]:
            print(f"      {e['kind']:20} {str(e['rect']):26} opaque {e['opaque']:>9} written {e['written']:>9} {e['state']}; {e['storage']}; {e['candidate']}")
    for name, t in got["times"]["steps"].items():
        print(f"  time {name:32} n {t['n']:5} mean {t['mean_us']:7.0f} us, p99 {t['p99_us']:7.0f} us, max {t['max_us']:7.0f} us")
    walk = got["pixels"]["steps"].get("damage walk")
    if walk:
        print(f"  time {'damage walk (read apart)':32} n {walk['n']:5} mean {walk['mean_us']:7.0f} us, p99 {walk['p99_us']:7.0f} us")
    if got["screen"]:
        print(f"  screen: {json.dumps(got['screen'])}; buffer drawn into: {got['times']['buffer'] or got['pixels']['buffer']}")


def headless(target, names, seconds):
    out = {}
    with tempfile.TemporaryDirectory(prefix="rouge-frame-cost-") as work:
        sizes = [((2560, 1600), 2, None, names), ((5120, 2880), 2, None, names)]
        # What a scale between whole ones adds, both ways.
        last = [n for n in ("scroll",) if n in names]
        sizes += [((5120, 2880), 1.5, way, last) for way in ("shrink", "exact")]
        for i, (size, scale, way, scenes) in enumerate(sizes):
            for name in scenes:
                rt = os.path.join(work, f"{i}-{name}")
                os.mkdir(rt, 0o700)
                hc.SIZE = size
                args = ("--no-shell-folders", "--scale", str(scale), *(("--scale-way", way) if way else ()))
                # The bar and the dock are a shell piece's: only those have layers.
                path = os.path.join(rt, "shell.sock")
                listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                listener.bind(path)
                listener.listen(4)
                probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
                args = (*args, "--shell", f"{probe} --connect {path}")
                comp, ctl, cenv, log = hc.start("gles", target, rt, "wayland-cost", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, args, plain=False)
                scene = Scene(target, cenv, ctl)
                title = f"{name}, {size[0]}x{size[1]} at {scale}" + (f", {way}" if way else "")
                try:
                    points = (int(size[0] / scale), int(size[1] / scale))
                    shell = hc.ShellProbe(listener)
                    for line in ("layer bar top 0 28 cc222222 anchor=tlr exclusive=28 keyboard=none",
                                 f"layer dock top {points[0] // 2} 64 cc333333 anchor=b margin=8 keyboard=none"):
                        answer = shell(line)
                        if not answer.startswith("configured"):
                            raise RuntimeError(f"{line}: {answer}")
                    window = make(scene, name, points)
                    time.sleep(1.0)
                    got = read(ctl, window, seconds, True)
                    show(title, got)
                    out[title] = got
                finally:
                    scene.close()
                    hc.stop(comp, log)
                    listener.close()
    return out


def running(target, names, seconds):
    rt, display = os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]
    ctl = os.path.join(rt, display + ".control")
    info = hc.ask(ctl, {"cmd": "info"})["output"]
    points = (int(info["size"][0] / info["scale"]), int(info["size"][1] / info["scale"]))
    out = {}
    for name in names:
        scene = Scene(target, dict(os.environ), ctl)
        title = f"{name}, {info['size'][0]}x{info['size'][1]} at {info['scale']}, running"
        try:
            window = make(scene, name, points)
            time.sleep(1.0)
            if window:
                at = {k: window[k] for k in ("x", "y", "width", "height")}
                print(f"DRAG NOW, for {seconds} s: the frontmost window, {json.dumps(at)}", flush=True)
            out[title] = read(ctl, window, seconds, False)
            show(title, out[title])
        finally:
            scene.close()
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--read", type=float, metavar="SECONDS", help="against the running session, each scene read this long")
    ap.add_argument("--only", help="some scenes, comma-separated: " + ", ".join(SCENES))
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked")
    ap.add_argument("--json", help="all that was read, written there")
    a = ap.parse_args()
    names = [n for n in SCENES if not a.only or n in a.only.split(",")]
    got = running(a.target, names, a.read) if a.read else headless(a.target, names, 2.0)
    if a.json:
        with open(a.json, "w") as f:
            json.dump(got, f)
    print(f"DONE: {len(got)} scenes read", flush=True)


if __name__ == "__main__":
    main()
