#!/usr/bin/env python3
"""Control for the JS-block test: frame rate on the Motion tab while (a) the app's JavaScript
spins for 2 s and (b) a separate process spins for 2 s, three times each, alternating.
    dev/block_control.py [node|bun]"""
import json, os, subprocess, sys, threading, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from bench import App, ROOT  # noqa: E402


class A:
    runtime = sys.argv[1] if len(sys.argv) > 1 else "node"
    bundle = "dist/app.mjs"
    painter = "cpu"


def fps(a, secs):
    f0, t0 = a.frame(), time.time()
    time.sleep(secs)
    return round((a.frame() - f0) / (time.time() - t0), 1)


a = App(A(), tab="motion")
a.wait_first_frame()
a.wait_sockets()
time.sleep(1.5)
res = {"idle": [], "js_spin": [], "other_process_spin": []}
for i in range(3):
    res["idle"].append(fps(a, 1.8))
    th = threading.Thread(target=lambda: a.probe({"op": "block", "ms": 2000}, timeout=10))
    th.start(); time.sleep(0.1)
    res["js_spin"].append(fps(a, 1.8))
    th.join()
    time.sleep(0.3)
    p = subprocess.Popen([sys.executable, "-c", "import time\nt=time.time()\nwhile time.time()-t<2: pass"])
    time.sleep(0.1)
    res["other_process_spin"].append(fps(a, 1.8))
    p.wait()
    time.sleep(0.3)
a.stop()
res["load"] = open("/proc/loadavg").read().split()[:3]
print(json.dumps(res))
json.dump(res, open(os.path.join(ROOT, "results", f"block-control-{A.runtime}.json"), "w"), indent=1)
