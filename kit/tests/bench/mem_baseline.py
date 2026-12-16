#!/usr/bin/env python3
"""PSS of an idle Node that only starts one worker thread (the launcher's shape without the
window and without the app), to split the app's memory into runtime and the rest.
    tests/bench/mem_baseline.py"""
import json, os, subprocess, sys, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import NODE, RESULTS, pss_kb  # noqa: E402

CODE = "import { Worker } from 'node:worker_threads'; new Worker('setInterval(() => {}, 1 << 30)', { eval: true }); setInterval(() => {}, 1 << 30);"
res = {}
for arena in ("default", "1"):
    env = dict(os.environ, DO_NOT_TRACK="1")
    if arena == "1":
        env["MALLOC_ARENA_MAX"] = "1"
    p = subprocess.Popen([NODE, "--input-type=module", "-e", CODE], env=env)
    time.sleep(2.0)
    res[f"node, arenas {arena}"] = round(pss_kb(p.pid) / 1024, 1)
    p.kill()
    p.wait()
print(json.dumps(res))
json.dump(res, open(os.path.join(RESULTS, "mem-baseline.json"), "w"), indent=1)
