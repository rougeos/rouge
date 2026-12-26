#!/usr/bin/env python3
"""T1729: the calls of a pass that hand work to the card, by who makes them. Headless compositors
of its own with a bar, a dock and a side panel as shell surfaces; a counting build only (probe.rs).

    python3 -I test/calls/count.py --target DIR --node /dev/dri/cardN --out FILE.json
"""
import argparse
import collections
import importlib.util
import itertools
import json
import os
import socket
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
_spec = importlib.util.spec_from_file_location("headless_check", os.path.join(HERE, "..", "headless-check.py"))
hc = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(hc)

SIZE, POINTS = (2560, 1600), (1280, 800)
WINDOW = (1000, 700)
COLORS = ("2e5a88", "88502e", "3a7a3a", "7a3a7a", "7a7a3a", "3a7a7a")
HANDED = ("glFenceSync", "glWaitSync", "glInvalidateFramebuffer", "glFlush", "glFinish")


def said(answer, what):
    if not answer.startswith(("ok", "configured")):
        raise RuntimeError(f"{what}: {answer!r}")


def layer(shell, name, level, w, h, color, place, material):
    said(shell(f"layer {name} {level} {w} {h} {color} {place} keyboard=none"), name)
    if material:
        said(shell(f"material layer:{name} rects 0 0 {w} {h} 0"), f"{name}'s material")
        said(shell(f"material layer:{name} commit"), f"{name}'s material")


def run(a, work, tag, kind, windows, blurs, changing, extra=None):
    rt = os.path.join(work, tag)
    os.mkdir(rt, 0o700)
    hc.SIZE = SIZE
    path = os.path.join(rt, "shell.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.join(a.target, "examples", "probe-client")
    counted = os.path.join(rt, "counted")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_REFRESH": "60",
           "ROUGE_COMPOSITOR_TEST_DMABUF_NODE": a.node, "ROUGE_PROBE_OUT": counted, **(extra or {})}
    comp, ctl, cenv, log = hc.start("gles", a.target, rt, "wayland-count", env,
                                    ("--no-shell-folders", "--scale", "2", "--shell", f"{probe} --connect {path}"), plain=False)
    apps = []
    try:
        shell = hc.ShellProbe(listener)
        # One blur: the dock. Three: the bar and the panel too.
        layer(shell, "bar", "top", POINTS[0], 28, "cc222222", "anchor=tlr exclusive=28", blurs >= 3)
        layer(shell, "dock", "top", POINTS[0] // 2, 64, "cc333333", "anchor=b margin=8", blurs >= 1)
        layer(shell, "panel", "overlay", 240, 560, "cc444444", "anchor=r margin=8", blurs >= 3)
        for k in range(windows):
            before = {w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]}
            w, h = WINDOW
            if kind == "dmabuf":
                app = hc.Held(a.target, cenv, a.node)
                said(app(f"open {w} {h} {COLORS[k]}"), "a window of the card's pictures")
            else:
                app = hc.Probe(a.target, cenv)
                color = "cc" + COLORS[k] if kind == "shm-material" else COLORS[k]
                said(app(f"toplevel {w} {h} {color}"), "a window")
                if kind != "shm-plain":
                    app("shape radius 18")
                    app("shape commit")
                if kind == "shm-material":
                    said(app(f"material win rects 0 0 {w} {h} 18"), "a window's material")
                    said(app("material win commit"), "a window's material")
            apps.append(app)
            if not hc.wait_for(lambda: [x for x in hc.ask(ctl, {"cmd": "windows"})["windows"] if x["id"] not in before and x["mapped"]], 10):
                raise RuntimeError("a window did not open")
        time.sleep(0.5)
        listed = [[w[k] for k in ("x", "y", "width", "height")] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]]
        # The first opened is under the others.
        for app in apps if changing == "all" else apps[:1]:
            said_nothing = f"spin {WINDOW[0]} {WINDOW[1]} 6080c0 60" if kind == "dmabuf" else "damages 1 8192 32 1000000"
            app.p.stdin.write(said_nothing + "\n")
            app.p.stdin.flush()
        time.sleep(2.0)
        material = hc.ask(ctl, {"cmd": "material"})
        from_byte, b0 = os.path.getsize(counted), material["stats"]["blurs"]
        time.sleep(a.seconds)
        with open(counted) as f:
            f.seek(from_byte)
            lines = f.read().split("\n")[1:-1]
        b1 = hc.ask(ctl, {"cmd": "material"})["stats"]["blurs"]
    finally:
        for app in apps:
            app.p.kill()
            app.close()
        hc.stop(comp, log)
        listener.close()
    total, passes = collections.Counter(), 0
    for line in lines:
        items = [i.split("|", 1) for i in line.split("\t")[1:]]
        if not any(key.startswith("glDraw") for _, key in items):
            continue
        passes += 1
        for n, key in items:
            total[key] += int(n)
    if passes < 5:
        raise RuntimeError(f"{passes} passes that drew: not counted")
    keys = {k: n / passes for k, n in total.items()}

    def of(*names):
        return sum(n for k, n in keys.items() if k.split("|", 1)[0] in names)

    r = {"tag": tag, "kind": kind, "windows": windows, "blurs": blurs, "changing": changing, "passes": passes,
         "blurs_a_pass": (b1 - b0) / passes, "listed": listed, "keys": keys, "handed": of(*HANDED)}
    print(f"{tag:<28} passes {passes:>4}  handed {r['handed']:6.1f} = fence {of('glFenceSync'):5.1f} wait {of('glWaitSync'):5.1f} "
          f"invalidate {of('glInvalidateFramebuffer'):4.1f} flush {of('glFlush'):4.1f} finish {of('glFinish'):4.1f} | "
          f"eglsync {of('eglCreateSync', 'eglCreateSyncKHR'):4.1f} draws {of('glDrawArrays', 'glDrawArraysInstanced'):5.1f} "
          f"uploads {of('glTexImage2D', 'glTexSubImage2D'):4.1f} card pictures {of('glEGLImageTargetTexture2DOES'):4.1f} "
          f"blurs {r['blurs_a_pass']:4.1f}", flush=True)
    return r


def picture(a, work, tag, color, extra):
    """A scene that has moved and stands still: shared and card pictures, three blurs."""
    rt = os.path.join(work, tag)
    os.mkdir(rt, 0o700)
    hc.SIZE = SIZE
    path = os.path.join(rt, "shell.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    probe = os.path.join(a.target, "examples", "probe-client")
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_FLIPS": "1", "ROUGE_COMPOSITOR_TEST_DMABUF_NODE": a.node,
           "ROUGE_PROBE_OUT": os.path.join(rt, "counted"), **extra}
    comp, ctl, cenv, log = hc.start("gles", a.target, rt, "wayland-picture", env,
                                    ("--no-shell-folders", "--scale", "2", "--shell", f"{probe} --connect {path}"), plain=False)
    apps = []
    try:
        shell = hc.ShellProbe(listener)
        layer(shell, "bar", "top", POINTS[0], 28, "cc222222", "anchor=tlr exclusive=28", True)
        layer(shell, "dock", "top", POINTS[0] // 2, 64, "cc333333", "anchor=b margin=8", True)
        layer(shell, "panel", "overlay", 240, 560, "cc444444", "anchor=r margin=8", True)
        w, h = WINDOW
        first = hc.Held(a.target, cenv, a.node)
        apps.append(first)
        said(first(f"open {w} {h} {color}"), "a window of the card's pictures")
        for own in ("2e5a88", "cc88502e"):
            app = hc.Probe(a.target, cenv)
            apps.append(app)
            said(app(f"toplevel {w} {h} {own}"), "a window")
            app("shape radius 18")
            app("shape commit")
        said(app(f"material win rects 0 0 {w} {h} 18"), "a window's material")
        said(app("material win commit"), "a window's material")
        time.sleep(1.0)
        # Drawn again a few times, the same picture each time, one window after the other.
        for app in apps[1:]:
            said(app("damages 1 8192 32 5", 30), "drawn again")
        said(first(f"spin 1000 700 {color} 1", 30), "drawn again")
        time.sleep(2.0)
        return hc.ask(ctl, {"cmd": "picture"}, timeout=30)["png"]
    finally:
        for app in apps:
            app.p.kill()
            app.close()
        hc.stop(comp, log)
        listener.close()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--target", required=True)
    ap.add_argument("--node", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--seconds", type=float, default=4.0)
    ap.add_argument("--pictures-only", action="store_true")
    a = ap.parse_args()
    a.target = os.path.abspath(a.target)
    scenes = [(f"{kind}-w{w}-b{b}-{c}", kind, w, b, c, None) for kind, w, b, c in
              itertools.product(("shm", "shm-plain", "dmabuf"), (1, 3, 6), (0, 1, 3), ("one", "all"))]
    scenes += [(f"shm-material-w{w}-b0-{c}", "shm-material", w, 0, c, None) for w, c in itertools.product((1, 3, 6), ("one", "all"))]
    # The control (one fence more must show), and the painter's own fences left to chance.
    scenes += [("planted-shm-w3-b1-all", "shm", 3, 1, "all", {"ROUGE_PROBE_PLANT": "1"}),
               ("natural-shm-w3-b1-all", "shm", 3, 1, "all", {"ROUGE_PROBE_NATURAL": "1"})]
    # Every scene a second time, drawn by a renderer without fencing.
    scenes += [("nofence-" + tag, kind, w, b, c, {**(extra or {}), "ROUGE_PROBE_NO_FENCING": "1"}) for tag, kind, w, b, c, extra in scenes]
    results, failed = [], []
    with tempfile.TemporaryDirectory(prefix="rouge-count-") as work:
        with_fences = picture(a, work, "picture-1", "2e5a88", {})
        again = picture(a, work, "picture-2", "2e5a88", {})
        without = picture(a, work, "picture-3", "2e5a88", {"ROUGE_PROBE_NO_FENCING": "1"})
        other = picture(a, work, "picture-4", "88502e", {})
        print(f"PICTURES same twice: {with_fences == again}; without fencing the same to the byte: {with_fences == without}; "
              f"another color seen as another picture: {with_fences != other}; {len(with_fences)} bytes of png", flush=True)
        if not (with_fences == again == without != other):
            failed.append("pictures")
        for scene in [] if a.pictures_only else scenes:
            try:
                results.append(run(a, work, *scene))
            except (RuntimeError, AssertionError, KeyError, OSError) as e:
                failed.append(scene[0])
                print(f"NOT COUNTED {scene[0]}: {e!r}", flush=True)
    with open(a.out, "w") as f:
        json.dump(results, f)
    print(f"COUNTED {len(results)} of {len(scenes)}; not counted: {failed or 'none'}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
