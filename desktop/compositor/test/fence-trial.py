#!/usr/bin/env python3
"""A trial of T1573, not for landing: what a picture that is not finished does to everything else.

A window of fence-client (vgem, finished MILLIS after its commit) beside an animating shm window,
with the pointer moved all the time. For each renderer and delay: the times between the
compositor's frames, how long a request of the pointer's takes to be answered, and the color of the
slow window in the composed picture (red: taken unfinished)."""

import importlib.util
import os
import subprocess
import sys
import tempfile
import threading
import time

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

CARD = sys.argv[1]
TARGET = sys.argv[2]


def pct(v, p):
    v = sorted(v)
    return v[min(len(v) - 1, int(len(v) * p))] if v else float("nan")


def run(renderer, late):
    rt = tempfile.mkdtemp()
    os.chmod(rt, 0o700)
    comp, ctl, env, log = hc.start(renderer, TARGET, rt, "wayland-f", extra_env={
        "ROUGE_TRIAL_DMABUF": CARD, "ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    apps = []
    try:
        apps.append(subprocess.Popen([f"{TARGET}/examples/test-client", "300", "200", "0000ff", "beside", "animate"],
                                     env=env, stdout=subprocess.DEVNULL))
        time.sleep(0.8)
        out = open(rt + "/fence", "w")
        if late >= 0:
            apps.append(subprocess.Popen([f"{TARGET}/examples/fence-client", CARD, str(late)], env=env,
                                         stdout=out, stderr=subprocess.STDOUT))
        time.sleep(1.5)
        frames, waits, colors, moved = {}, [], [], []
        geometry = ""
        stop = time.monotonic() + 4
        i = 0
        while time.monotonic() < stop:
            i += 1
            t = time.monotonic()
            r = hc.ask(ctl, {"cmd": "test_motion", "x": 100 + i % 200, "y": 100}, timeout=15)
            waits.append((time.monotonic() - t) * 1000)
            moved.append(r.get("ok", True))
            if i % 20 == 0:
                for at, took in hc.ask(ctl, {"cmd": "frames"}, timeout=15)["frames"]["recent"]:
                    frames[at] = took
            if i % 7 == 0 and late >= 0:
                w = hc.window(ctl, "org.rouge.FenceTrial")
                o = hc.window(ctl, "org.rouge.CompositorTest")
                if w and o:
                    # A point of the slow window that the other one does not cover, well inside.
                    at = next(((x, y) for y in range(int(w["y"]) + 20, int(w["y"] + w["height"]) - 20, 10)
                               for x in range(int(w["x"]) + 20, int(w["x"] + w["width"]) - 20, 10)
                               if not (o["x"] - 40 <= x < o["x"] + o["width"] + 40 and o["y"] - 60 <= y < o["y"] + o["height"] + 40)), None)
                    geometry = f"slow {w['x']},{w['y']} {w['width']}x{w['height']}; other {o['x']},{o['y']} {o['width']}x{o['height']}; point {at}"
                    if at:
                        pic = hc.ask(ctl, {"cmd": "picture"}, timeout=15)
                        size_w, _, rows = hc.png_rgba(pic["png"])
                        scale = size_w / hc.SIZE[0]
                        c = hc.pixel(rows, int(at[0] * scale), int(at[1] * scale))
                        colors.append("red" if c[0] > 200 and c[1] < 60 else "green" if c[1] > 200 and c[0] < 60 else str(c))
            time.sleep(0.008)
        times = sorted(frames)
        gaps = [b - a for a, b in zip(times, times[1:])]
        said = open(rt + "/fence").read().splitlines()
        print(f"{renderer} late={late}ms: frames {len(times)}; between them ms p50 {pct(gaps, .5):.1f} p90 {pct(gaps, .9):.1f} "
              f"max {max(gaps, default=0):.1f}; draw us p50 {pct(list(frames.values()), .5):.0f} p99 {pct(list(frames.values()), .99):.0f}; "
              f"pointer answered ms p50 {pct(waits, .5):.1f} p90 {pct(waits, .9):.1f} max {max(waits):.1f} ({len(waits)} moves, "
              f"all taken {all(moved)}); slow pictures committed {sum(l.startswith('committed') for l in said)}; "
              f"slow window in composed pictures: {dict((c, colors.count(c)) for c in set(colors))}", flush=True)
        print("   " + geometry)
        if late >= 0 and not colors:
            print("   fence-client said:", said[-5:])
    except Exception as e:
        print(f"{renderer} late={late}: broke off: {e!r}", flush=True)
        print(open(os.path.join(rt, "wayland-f.log")).read()[-1500:])
    finally:
        for a in apps:
            a.kill()
        hc.stop(comp, log)
        text = open(os.path.join(rt, "wayland-f.log")).read()
        for l in [l for l in text.splitlines() if "WARN" in l or "ERROR" in l][:5]:
            print("   log:", l[:250])


for renderer in ("pixman", "gles"):
    for late in (-1, 0, 100):
        run(renderer, late)
print("trial done")
