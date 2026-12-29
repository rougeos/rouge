#!/usr/bin/env python3
"""What a frame is made of, in six scenes of opaque windows, two with our material, one with the desktop's
edge that moves and one with two screens (T1567; docs/proposals/frame-cost.md).

Each scene is made with probe windows, which move by themselves, and read through the control
socket's `frame_cost`: first the pixels, then our own time by steps, never both at once.

The windows are test windows. The counts are of the screen's pixels and say nothing of a
card's time.

    python3 -I test/frame-cost.py [--only SCENE,...] [--json FILE] [--elements]
        on a headless compositor of its own, at 2560x1600 and 5120x2880 at 2 (`scroll` also at
        1.5, both ways), with a bar and a dock. After `cargo build --profile checked --features
        test-hooks --bins --examples`. The times of a runner with no graphics card say nothing of a card.

    python3 -I test/frame-cost.py --read SECONDS [--only SCENE,...] [--json FILE] [--elements]
        against the running session ($XDG_RUNTIME_DIR, $WAYLAND_DISPLAY), whose compositor has
        its control socket on: each scene's windows are opened in it, read for SECONDS and
        closed; `frame_cost` is off again after. Nothing else is changed. A running session takes
        no test input: the window of the scenes `drag` and `material-drag` is to be dragged by
        hand or by a script of the caller's while it is read.

A scene is a few lines; --elements adds each element of the last frame, and --json holds all.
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
SCENES = ("rest", "drag", "scroll", "video", "full-window", "full-video", "material-scroll", "material-drag", "edge", "two-screens")
# In a headless compositor alone: a second screen is added there, and the edge is the session's own program's.
HEADLESS = ("edge", "two-screens")
# A material window's frame round its opaque middle, in points: left, top, right, bottom.
FRAME = (200, 52, 12, 12)
# The surface beside the desktop's edge, and how far in that goes (edge.rs, T1731).
COLUMN, END = "org.rouge.Shell.column", 392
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

    def material_window(self, w, h):
        """A translucent window with our material over the whole of it and an opaque middle (a
        child): the material's blur shows all round the content."""
        p, listing = self.window(w, h, "ccffffff")
        left, top, right, bottom = FRAME
        middle = (left, top, w - left - right, h - top - bottom)
        p("subsurfaces 1 {} {} {} {} f2f2f2".format(*middle))
        p(f"material win rects 0 0 {w} {h} {RADIUS}")
        p("material win commit")
        return p, listing, middle

    def close(self):
        for p in self.probes:
            # A probe that animates reads no more: ended, not asked.
            p.p.kill()
            p.close()


def animate(probe, side, at=(0, 0)):
    """The window drawn again at each of its frame callbacks: a square of `side` pixels of its
    buffer changed (or "WIDTHxHEIGHT"), its corner `at`."""
    probe.p.stdin.write(f"damages 1 {side} 32 {FRAMES} {at[0]} {at[1]}\n")
    probe.p.stdin.flush()


def two_screens(scene, points):
    """A 5K screen at 2 beside the first (T985): on each, a window that changes a part of itself at
    each of its frames. Headless only."""
    ctl = scene.ctl
    r = hc.ask(ctl, {"cmd": "test_screen_add", "width": 5120, "height": 2880, "scale": 2})
    if not r.get("ok"):
        raise RuntimeError(f"test_screen_add: {r}")
    pw, ph = points
    moved, at = scene.window(pw // 2, ph // 2, "2e5a88")
    for command, words in (("test_button", {"state": "press"}), (None, None), ("test_motion", {"x": pw + 200}), ("test_button", {"x": pw + 200, "state": "release"})):
        if command is None:
            moved("serial")
            moved("move")
            continue
        r = hc.ask(ctl, {"cmd": command, "x": at["x"] + 40, "y": at["y"] + 30, **words})
        if not r.get("ok"):
            raise RuntimeError(f"{command}: {r}")
    time.sleep(0.3)
    now = max(hc.ask(ctl, {"cmd": "windows"})["windows"], key=lambda w: w["x"])
    if now["x"] < pw:
        raise RuntimeError(f"the window was not moved to the second screen: {now}")
    animate(moved, 256)
    p, _ = scene.window(pw * 3 // 4, ph * 3 // 4, "f2f2f2")
    animate(p, 256)


def make(scene, name, points):
    """The scene's windows on an output of `points`; returns the window that a drag takes."""
    pw, ph = points
    large = (pw * 3 // 4, ph * 3 // 4)
    if name == "two-screens":
        two_screens(scene, points)
    elif name == "rest":
        scene.window(pw // 2, ph // 2, "2e5a88")
        p, _ = scene.window(*large, "f2f2f2")
        animate(p, 16, (large[0] // 3, large[1] // 3))
    elif name == "drag":
        scene.window(*large, "2e5a88")
        scene.window(pw // 2, ph // 2, "88502e")
        return scene.window(pw // 2, ph // 2, "f2f2f2")[1]
    elif name in ("scroll", "edge"):
        # (The edge moves over the same windows, which are still then.)
        scene.window(pw // 2, ph // 2, "2e5a88")
        p, _ = scene.window(*large, "f2f2f2")
        if name == "scroll":
            animate(p, 8192)
    elif name == "material-scroll":
        scene.window(*large, "2e5a88")
        p, _, middle = scene.material_window(*large)
        # What changes is the content alone, as when a list scrolls.
        animate(p, f"{middle[2]}x{middle[3]}", middle[:2])
    elif name == "material-drag":
        scene.window(*large, "2e5a88")
        return scene.material_window(pw // 2, ph // 2)[1]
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


def move_edge(shell, seconds):
    """The desktop's end edge in and back again and again, each a whole movement (headless)."""
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        for line in ({"area": "in", "end": END}, {"area": "back"}):
            wrote = shell("feed-write " + (json.dumps(line) + "\n").encode().hex())
            if wrote != "wrote":
                raise RuntimeError(f"{line}: {wrote}")
            time.sleep(0.7)


def blurs(ctl):
    """Whether materials are blurred, and how many blurs have been made so far."""
    r = hc.ask(ctl, {"cmd": "material"})
    return r["drawn"], r["stats"]["blurs"]


def read(ctl, seconds, act=time.sleep, output=None):
    """The pixels, then the times, over `seconds` in all, while `act` goes on for as long as it is told; of
    the screen `output`, where given."""
    out = {}
    on = {"output": output} if output else {}
    try:
        for mode in ("pixels", "times"):
            r = hc.ask(ctl, {"cmd": "frame_cost", "mode": mode, "age": 2, **on})
            if not r.get("ok"):
                raise RuntimeError(f"frame_cost: {r}")
            before = blurs(ctl)[1]
            act(seconds / 2)
            drawn, after = blurs(ctl)
            r = hc.ask(ctl, {"cmd": "frame_cost"}, timeout=30)
            out[mode] = r["cost"]
            out["screen"] = r["screen"]
            if mode == "pixels":
                out["material"] = {"drawn": drawn, "blurs": after - before}
    finally:
        hc.ask(ctl, {"cmd": "frame_cost", "mode": "off"})
    return out


def show(title, got, elements):
    print(f"=== {title}", flush=True)
    if not got["pixels"]["passes"]:
        print("  no frame was drawn while it was read (a window to be dragged: was it?)")
    for name, p in got["pixels"]["passes"].items():
        n = max(p["frames"], 1)
        mp = lambda v: f"{v / n / 1e6:.3f}"
        s = p["sum"]
        print(f"  {name}, {p['frames']} frames, Mpx a frame: changed {mp(s['changed'])}, written {mp(s['written'])}, "
              f"twice {mp(s['written'] - s['once'])}, blended {mp(s['blended'])}, corners {mp(s['corners'])}; most written in one {p['most'] / 1e6:.3f}")
        kinds = sorted(p["by_kind"].items(), key=lambda kv: -kv[1]["written"])
        print("    written/covered: " + ", ".join(f"{k} {mp(v['written'])}/{mp(v['covered'])}" for k, v in kinds))
        under = ", ".join(f"{k} {mp(v)}" for k, v in sorted(p["under"].items(), key=lambda kv: -kv[1]) if v)
        print(f"    under what does not say it is opaque: {under or 'nothing'}")
        said = sorted({f"{e['kind']} {e['state']}" for e in p["last"] if e["state"] not in ("drawn", "not seen")})
        if said:
            print(f"    the card: {'; '.join(said)}")
        if elements:
            for e in p["last"]:
                print(f"      {e['kind']:20} {str(e['rect']):26} opaque {e['opaque']:>9} written {e['written']:>9} {e['state']}; {e['storage']}; {e['candidate']}")
    steps = dict(got["times"]["steps"])
    walk = got["pixels"]["steps"].get("damage walk")
    if walk:
        steps["damage walk (read apart)"] = walk
    # A scene gives some tens of frames: too few for a 99th, so the middle and the largest.
    print("  processor, us (n, middle, largest): " + ", ".join(f"{k} {t['n']}, {t['p50_us']:.0f}, {t['max_us']:.0f}" for k, t in steps.items()))
    if "video" in title:
        print("    compose holds the test client's picture copied from shared memory: an app that draws on the card costs other")
    m = got["material"]
    if m["blurs"] or title.startswith("material"):
        print(f"  materials blurred: {'yes' if m['drawn'] else 'NO, the scene says nothing of the material'}; blurs made while counted: {m['blurs']}")
    screen = got["screen"]
    if screen:
        print(f"  screen: {screen['format']}, plain layout only: {screen['plain_only']}; shared {screen['both']}, renderer only "
              f"{screen['renderer_only']}, plane only {screen['plane_only']}; planes: overlay {screen['overlay_planes']}, "
              f"pointer {screen['cursor_planes']}; drawn into: {got['times']['buffer'] or got['pixels']['buffer']}")


def headless(target, names, seconds, elements):
    out = {}
    with tempfile.TemporaryDirectory(prefix="rouge-frame-cost-") as work:
        # (The two screens are one reading, made from the first size.)
        sizes = [((2560, 1600), 2, None, names), ((5120, 2880), 2, None, [n for n in names if n != "two-screens"])]
        # What a scale between whole ones adds, both ways.
        last = [n for n in ("scroll",) if n in names]
        sizes += [((5120, 2880), 1.5, way, last) for way in ("shrink", "exact")]
        for i, (size, scale, way, scenes) in enumerate(sizes):
            for name in scenes:
                rt = os.path.join(work, f"{i}-{name}")
                os.mkdir(rt, 0o700)
                hc.SIZE = size
                # The bar and the dock are a shell piece's: only those have layers.
                folder, path = os.path.join(rt, "shell.d"), os.path.join(rt, "shell.sock")
                os.mkdir(folder, 0o700)
                listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
                listener.bind(path)
                listener.listen(4)
                probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
                with open(os.path.join(folder, "desk.shell"), "w") as f:
                    f.write(f"command = {probe} --connect {path}\nfeed = yes\narea = {COLUMN}\n")
                args = ("--scale", str(scale), *(("--scale-way", way) if way else ()), "--shell-folders", folder)
                comp, ctl, cenv, log = hc.start("gles", target, rt, "wayland-cost", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"}, args, plain=False)
                scene = Scene(target, cenv, ctl)
                title = f"{name}, {size[0]}x{size[1]} at {scale}" + (f", {way}" if way else "")
                try:
                    points = (int(size[0] / scale), int(size[1] / scale))
                    shell = hc.ShellProbe(listener)
                    for line in ("layer bar top 0 28 cc222222 anchor=tlr exclusive=28 keyboard=none",
                                 f"layer dock top {points[0] // 2} 64 cc333333 anchor=b margin=8 keyboard=none",
                                 *((f"layer {COLUMN} top {END} 0 01444444 anchor=tbr keyboard=exclusive",) if name == "edge" else ())):
                        answer = shell(line)
                        if not answer.startswith("configured"):
                            raise RuntimeError(f"{line}: {answer}")
                    window = make(scene, name, points)
                    act = (lambda s: drag(ctl, window, s)) if window else (lambda s: move_edge(shell, s)) if name == "edge" else time.sleep
                    time.sleep(1.0)
                    for output in ("HEADLESS-1", "HEADLESS-2") if name == "two-screens" else (None,):
                        of = f"{title}, {output} of two" if output else title
                        out[of] = read(ctl, seconds, act, output)
                        show(of, out[of], elements)
                finally:
                    scene.close()
                    hc.stop(comp, log)
                    listener.close()
    return out


def running(target, names, seconds, elements):
    rt, display = os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"]
    ctl = os.path.join(rt, display + ".control")
    info = hc.ask(ctl, {"cmd": "info"})["output"]
    points = (int(info["size"][0] / info["scale"]), int(info["size"][1] / info["scale"]))
    # Two machines' readings are laid side by side: what they were read from, said first.
    told = hc.ask(ctl, {"cmd": "info"})
    commit = told.get("commit") or "not told by `info`: name it beside these figures"
    print(f"The materials' kept pictures and a drag are as in the session: nothing here sets how a material is blurred, "
          f"and no input is sent.\nThe compositor's commit: {commit}", flush=True)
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
            out[title] = read(ctl, seconds)
            show(title, out[title], elements)
        finally:
            scene.close()
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--read", type=float, metavar="SECONDS", help="against the running session, each scene read this long")
    ap.add_argument("--only", help="some scenes, comma-separated: " + ", ".join(SCENES))
    ap.add_argument("--target", default=os.environ.get("CARGO_TARGET_DIR", "target") + "/checked")
    ap.add_argument("--json", help="all that was read, written there")
    ap.add_argument("--elements", action="store_true", help="each element of the last frame too")
    a = ap.parse_args()
    names = [n for n in SCENES if not a.read or n not in HEADLESS]
    if a.only:
        only = a.only.split(",")
        hc.only_known(only, names, "scene to read here")
        names = [n for n in names if n in only]
    got = running(a.target, names, a.read, a.elements) if a.read else headless(a.target, names, 2.0, a.elements)
    if a.json:
        with open(a.json, "w") as f:
            json.dump(got, f)
    print(f"DONE: {len(got)} scenes read", flush=True)


if __name__ == "__main__":
    main()
