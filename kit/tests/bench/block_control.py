#!/usr/bin/env python3
"""Control for the JS-block test: frame rate on the Motion tab while (a) the app's JavaScript
spins for 2 s and (b) a separate process spins for 2 s, three times each, alternating.
Inside a tests/lib/session.sh session.
    tests/bench/block_control.py"""
import json, os, subprocess, sys, threading, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, RESULTS, loadavg  # noqa: E402


def fps(a, secs):
    f0, t0 = a.frame(), time.time()
    time.sleep(secs)
    return round((a.frame() - f0) / (time.time() - t0), 1)


a = App(tab="motion")
a.wait_first_frame()
a.wait_sockets()
time.sleep(1.5)
res = {"idle": [], "js_spin": [], "other_process_spin": []}
try:
    for i in range(3):
        res["idle"].append(fps(a, 1.8))
        th = threading.Thread(target=lambda: a.probe({"op": "block", "ms": 2000}, timeout=10))
        th.start()
        time.sleep(0.1)
        res["js_spin"].append(fps(a, 1.8))
        th.join()
        time.sleep(0.3)
        p = subprocess.Popen([sys.executable, "-c", "import time\nt=time.time()\nwhile time.time()-t<2: pass"])
        time.sleep(0.1)
        res["other_process_spin"].append(fps(a, 1.8))
        p.wait()
        time.sleep(0.3)
finally:
    a.stop()
res["load"] = loadavg()
print(json.dumps(res))
json.dump(res, open(os.path.join(RESULTS, "block-control-node.json"), "w"), indent=1)
