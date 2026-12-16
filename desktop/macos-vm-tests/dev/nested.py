#!/usr/bin/env python3
"""Scroll chaining with a nested list, real wheel events: a 50-row list inside a 40-row list.
The wheel is turned over the inner list: 10 notches (the inner list should scroll, the outer not),
then 60 more (past the inner list's end: does the outer list take over?), then a trackpad flick.
The outer list's movement is read from the inner scroller's frame (it moves when the outer list
scrolls), after a 1.5 s pause; an image of our window after each stage is the evidence for the
inner list. -> ~/rouge-test/results/nested/{log.txt, <app>-<stage>.jpg}
"""
import os, re, subprocess, sys, time

T = os.path.expanduser("~/rouge-test")
VMT = os.path.join(T, "bin", "vmt")
APP = os.path.join(T, "dev", "vm-app.sh")
OUT = os.path.join(T, "results", "nested")
os.makedirs(OUT, exist_ok=True)
log = open(os.path.join(OUT, "log.txt"), "w")


def vmt(*a):
    return subprocess.run([VMT, *map(str, a)], capture_output=True, text=True).stdout


def inner_frame(pid, key):
    best = None
    for l in vmt("find", pid, "*").splitlines():
        m = re.search(r"frame=\((-?\d+),(-?\d+),(\d+),(\d+)\)", l)
        if not m:
            continue
        x, y, w, h = map(int, m.groups())
        if (key and f'id="{key}"' in l) or (not key and "AXScrollArea" in l and 200 <= h <= 240):
            best = (x, y, w, h)
    return best


for app, screen, key in [("axref-scroll", "x", None), ("rune", "scroll", "nested-inner"), ("rune-bounce", "scroll", "nested-inner"), ("nsh", "scroll", "scroll-inner")]:
    r = subprocess.run([APP, "start", app, screen], capture_output=True, text=True).stdout.split()
    pid, wid = int(r[0]), int(r[1])
    time.sleep(1.5)
    f0 = inner_frame(pid, key)
    print(f"## {app}: inner scroller {f0}", file=log, flush=True)
    if not f0:
        subprocess.run([APP, "stop"])
        continue
    cx, cy = f0[0] + f0[2] // 2, f0[1] + f0[3] // 2
    subprocess.run(["screencapture", "-x", "-o", f"-l{wid}", os.path.join(OUT, f"{app}-0.png")])
    for stage, n in (("10-notches", 10), ("70-notches", 60)):
        for _ in range(n):
            vmt("scroll", "wheel-down", cx, cy)
            time.sleep(0.05)
        time.sleep(1.5)
        f = inner_frame(pid, key)
        print(f"{app} {stage}: inner scroller {f}; outer moved {f0[1] - f[1] if f else '?'} pt", file=log, flush=True)
        subprocess.run(["screencapture", "-x", "-o", f"-l{wid}", os.path.join(OUT, f"{app}-{stage}.png")])
    vmt("scroll", "flick-mid", cx, cy)
    time.sleep(2.0)
    f = inner_frame(pid, key)
    print(f"{app} flick after: inner scroller {f}; outer moved {f0[1] - f[1] if f else '?'} pt", file=log, flush=True)
    subprocess.run(["screencapture", "-x", "-o", f"-l{wid}", os.path.join(OUT, f"{app}-flick.png")])
    subprocess.run([APP, "stop"])
    time.sleep(0.5)
for name in os.listdir(OUT):
    if name.endswith(".png"):
        p = os.path.join(OUT, name)
        subprocess.run(["sips", "-Z", "900", "-s", "format", "jpeg", p, "--out", p[:-4] + ".jpg"], capture_output=True)
        os.remove(p)
