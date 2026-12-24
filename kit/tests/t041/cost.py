#!/usr/bin/env python3
"""T041, a trial: CPU ms of the drawing thread for the first frame of 200 icons never drawn before, and for a frame that draws
the same ones again in another color. One start a line."""
import os, statistics, sys, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, threads, thread_delta  # noqa: E402


def cost(a, id):
    before = threads(a.p.pid)
    a.inspect.act(id)
    time.sleep(0.12)
    a.inspect.idle(10)
    time.sleep(0.12)
    return thread_delta(a.p.pid, before, threads(a.p.pid)).get("main", 0)


a = App(bundle=os.path.join(KIT, "packages", "components", "test", "app", "dist", "iconcost.mjs"), size="640x420")
try:
    a.wait_first_frame(30)
    a.wait_sockets()
    time.sleep(1)
    first, again = [], []
    for step in range(10):
        first.append(cost(a, "next"))
        again += [cost(a, "tint") for _ in range(3)]
    print(f"{sys.argv[1]}: 200 new icons {statistics.median(first):.1f} ms (each {' '.join(f'{x:.0f}' for x in first)}); the same again {statistics.median(again):.1f} ms", flush=True)
finally:
    a.stop()
